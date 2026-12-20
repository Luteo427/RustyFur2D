# NavigationSystem

[Все модули](README.md)

## `` NavModifierComponent:SetAreaClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewAreaClass `` | `` TSubclassOf<UNavArea> `` | — | — |

`` /Script/NavigationSystem.NavModifierComponent:SetAreaClass ``

## `` NavModifierComponent:SetAreaClassToReplace ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewAreaClassToReplace `` | `` TSubclassOf<UNavArea> `` | — | — |

`` /Script/NavigationSystem.NavModifierComponent:SetAreaClassToReplace ``

## `` NavModifierVolume:SetAreaClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewAreaClass `` | `` TSubclassOf<UNavArea> `` | — | `` None `` |

`` /Script/NavigationSystem.NavModifierVolume:SetAreaClass ``

## `` NavModifierVolume:SetAreaClassToReplace ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewAreaClassToReplace `` | `` TSubclassOf<UNavArea> `` | — | `` None `` |

`` /Script/NavigationSystem.NavModifierVolume:SetAreaClassToReplace ``

## `` NavRelevantComponent:SetNavigationRelevancy ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bRelevant `` | `` bool `` | — | — |

`` /Script/NavigationSystem.NavRelevantComponent:SetNavigationRelevancy ``

## `` NavSystemConfigOverride:ApplyChanges ``

функция сделана явной, поскольку на восстановление навигационной системы может затрачиваться большой объём памяти

Результат — `` void ``.

Категория — Navigation.

Флаги — Final, RequiredAPI, Native, Public, EditorOnly.

`` /Script/NavigationSystem.NavSystemConfigOverride:ApplyChanges ``

## `` NavigationPath:EnableDebugDrawing ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Debug.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bShouldDrawDebugData `` | `` bool `` | — | — |
| `` PathColor `` | `` FLinearColor `` | — | `` (R=1.000000,G=1.000000,B=1.000000,A=1.000000) `` |

`` /Script/NavigationSystem.NavigationPath:EnableDebugDrawing ``

## `` NavigationPath:EnableRecalculationOnInvalidation ``

Если включено, путь будет запрашивать перерасчёт в случае его аннулирования из-за изменений в фоновой навигации

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DoRecalculation `` | `` ENavigationOptionFlag `` | — | — |

`` /Script/NavigationSystem.NavigationPath:EnableRecalculationOnInvalidation ``

## `` NavigationPath:GetDebugString ``

Конец UObject

Результат — `` FString ``.

Категория — AI|Debug.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/NavigationSystem.NavigationPath:GetDebugString ``

## `` NavigationPath:GetLengthFromPosition ``

возвращает оставшуюся длину пути от положения, включая расстояние от положения до NextPathPoint

Результат — `` double ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Position `` | `` FVector `` | — | — |
| `` NextPathPointIndex `` | `` int32 `` | — | — |

`` /Script/NavigationSystem.NavigationPath:GetLengthFromPosition ``

## `` NavigationPath:GetPathCost ``

В метаданных движка назначение этой функции не описано.

Результат — `` double ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/NavigationSystem.NavigationPath:GetPathCost ``

## `` NavigationPath:GetPathLength ``

В метаданных движка назначение этой функции не описано.

Результат — `` double ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/NavigationSystem.NavigationPath:GetPathLength ``

## `` NavigationPath:IsPartial ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/NavigationSystem.NavigationPath:IsPartial ``

## `` NavigationPath:IsStringPulled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/NavigationSystem.NavigationPath:IsStringPulled ``

## `` NavigationPath:IsValid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/NavigationSystem.NavigationPath:IsValid ``

## `` NavigationSystemV1:FindPathToActorSynchronously ``

Мгновенно находит путь синхронно с FindPath. Основное преимущество этой функции над FindPathToLocationSynchronously состоит в том,
    что получаемый в результате путь будет автоматически обновлён, если актор цели перемещается на расстояние, превышающее TetherDistance, от последнего узла пути.
    @param PathfindingContext может иметь одно из следующих значений: NavigationData (например, актор Navmesh), пешка или контроллер. Этот параметр определяет свойства определённого запроса поиска пути

Результат — `` UNavigationPath* ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PathStart `` | `` FVector `` | out, reference, const | — |
| `` GoalActor `` | `` AActor* `` | — | — |
| `` TetherDistance `` | `` float `` | — | `` 50.000000 `` |
| `` PathfindingContext `` | `` AActor* `` | — | `` None `` |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | `` None `` |

`` /Script/NavigationSystem.NavigationSystemV1:FindPathToActorSynchronously ``

## `` NavigationSystemV1:FindPathToLocationSynchronously ``

Мгновенно находит путь синхронно с FindPath.
    @param PathfindingContext может иметь одно из следующих значений: NavigationData (например, актор NavMesh), пешка или контроллер. Этот параметр определяет свойства определённого запроса поиска пути

Результат — `` UNavigationPath* ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PathStart `` | `` FVector `` | out, reference, const | — |
| `` PathEnd `` | `` FVector `` | out, reference, const | — |
| `` PathfindingContext `` | `` AActor* `` | — | `` None `` |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | `` None `` |

`` /Script/NavigationSystem.NavigationSystemV1:FindPathToLocationSynchronously ``

## `` NavigationSystemV1:GetNavigationSystem ``

Функции схемы

Результат — `` UNavigationSystemV1* ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |

`` /Script/NavigationSystem.NavigationSystemV1:GetNavigationSystem ``

## `` NavigationSystemV1:GetPathCost ``

Может быть ресурсоёмким Использовать с осторожностью Вместо этого можно использовать UPathFollowingComponent::GetRemainingPathCost

Результат — `` TEnumAsByte<ENavigationQueryResult::Type> ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PathStart `` | `` FVector `` | out, reference, const | — |
| `` PathEnd `` | `` FVector `` | out, reference, const | — |
| `` PathCost `` | `` double `` | out | — |
| `` NavData `` | `` ANavigationData* `` | — | `` None `` |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | `` None `` |

`` /Script/NavigationSystem.NavigationSystemV1:GetPathCost ``

## `` NavigationSystemV1:GetPathLength ``

Может быть ресурсоёмким Использовать с осторожностью

Результат — `` TEnumAsByte<ENavigationQueryResult::Type> ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PathStart `` | `` FVector `` | out, reference, const | — |
| `` PathEnd `` | `` FVector `` | out, reference, const | — |
| `` PathLength `` | `` double `` | out | — |
| `` NavData `` | `` ANavigationData* `` | — | `` None `` |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | `` None `` |

`` /Script/NavigationSystem.NavigationSystemV1:GetPathLength ``

## `` NavigationSystemV1:IsNavigationBeingBuilt ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |

`` /Script/NavigationSystem.NavigationSystemV1:IsNavigationBeingBuilt ``

## `` NavigationSystemV1:IsNavigationBeingBuiltOrLocked ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |

`` /Script/NavigationSystem.NavigationSystemV1:IsNavigationBeingBuiltOrLocked ``

## `` NavigationSystemV1:K2_GetRandomLocationInNavigableRadius ``

Генерирует случайное местоположение в навигационном пространстве в пределах заданного радиуса от начала координат.
    @return Возвращаемое значение определяет успешность вызова

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Origin `` | `` FVector `` | out, reference, const | — |
| `` RandomLocation `` | `` FVector `` | out | — |
| `` Radius `` | `` float `` | — | — |
| `` NavData `` | `` ANavigationData* `` | — | `` None `` |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | `` None `` |

`` /Script/NavigationSystem.NavigationSystemV1:K2_GetRandomLocationInNavigableRadius ``

## `` NavigationSystemV1:K2_GetRandomPointInNavigableRadius ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Origin `` | `` FVector `` | out, reference, const | — |
| `` RandomLocation `` | `` FVector `` | out | — |
| `` Radius `` | `` float `` | — | — |
| `` NavData `` | `` ANavigationData* `` | — | `` None `` |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | `` None `` |

`` /Script/NavigationSystem.NavigationSystemV1:K2_GetRandomPointInNavigableRadius ``

## `` NavigationSystemV1:K2_GetRandomReachablePointInRadius ``

Генерирует случайное местоположение, доступное из заданного местоположения начала координат.
    @return Возвращаемое значение определяет успешность вызова

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Origin `` | `` FVector `` | out, reference, const | — |
| `` RandomLocation `` | `` FVector `` | out | — |
| `` Radius `` | `` float `` | — | — |
| `` NavData `` | `` ANavigationData* `` | — | `` None `` |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | `` None `` |

`` /Script/NavigationSystem.NavigationSystemV1:K2_GetRandomReachablePointInRadius ``

## `` NavigationSystemV1:K2_ProjectPointToNavigation ``

Проецировать точку на NavigationData

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Point `` | `` FVector `` | out, reference, const | — |
| `` ProjectedLocation `` | `` FVector `` | out | — |
| `` NavData `` | `` ANavigationData* `` | — | — |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | — |
| `` QueryExtent `` | `` FVector `` | const | — |

`` /Script/NavigationSystem.NavigationSystemV1:K2_ProjectPointToNavigation ``

## `` NavigationSystemV1:K2_ReplaceAreaInOctreeData ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | const | — |
| `` OldArea `` | `` TSubclassOf<UNavArea> `` | — | — |
| `` NewArea `` | `` TSubclassOf<UNavArea> `` | — | — |

`` /Script/NavigationSystem.NavigationSystemV1:K2_ReplaceAreaInOctreeData ``

## `` NavigationSystemV1:NavigationRaycast ``

Выполняет рейкастинг для NavigationData, подходящих для указанного источника запроса.
    @param Querier будет использоваться, если не переданы данные навигации по умолчанию.
    @param HitLocation если линия была перекрыта, для этого параметра будет установлено значение места попадания. В противном случае содержит SegmentEnd
    @return true если на линии от RayStart до RayEnd имеется препятствие. Кроме этого, значение true при отсутствии данных навигации

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` RayStart `` | `` FVector `` | out, reference, const | — |
| `` RayEnd `` | `` FVector `` | out, reference, const | — |
| `` HitLocation `` | `` FVector `` | out | — |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | `` None `` |
| `` Querier `` | `` AController* `` | — | `` None `` |

`` /Script/NavigationSystem.NavigationSystemV1:NavigationRaycast ``

## `` NavigationSystemV1:OnNavigationBoundsUpdated ``

@todo документ

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NavVolume `` | `` ANavMeshBoundsVolume* `` | — | — |

`` /Script/NavigationSystem.NavigationSystemV1:OnNavigationBoundsUpdated ``

## `` NavigationSystemV1:RegisterNavigationInvoker ``

Регистрирует данный актор как "магнит навигации", что означает, что навигационная система будет
    следить за тем, чтобы навигация генерировалась в указанном радиусе вокруг этого актора.
    @note: необходимо, чтобы для параметра GenerateNavigationOnlyAroundNavigationInvokers системы NavigationSystem было задано значение true,
            чтобы реализовать эту функцию

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Invoker `` | `` AActor* `` | — | — |
| `` TileGenerationRadius `` | `` float `` | — | `` 3000.000000 `` |
| `` TileRemovalRadius `` | `` float `` | — | `` 5000.000000 `` |

`` /Script/NavigationSystem.NavigationSystemV1:RegisterNavigationInvoker ``

## `` NavigationSystemV1:ResetMaxSimultaneousTileGenerationJobsCount ``

Восстанавливает предел одновременных задач генерации плиток NavMesh к значению по умолчанию из настроек проекта

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/NavigationSystem.NavigationSystemV1:ResetMaxSimultaneousTileGenerationJobsCount ``

## `` NavigationSystemV1:SetGeometryGatheringMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Navigation|Generation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMode `` | `` ENavDataGatheringModeConfig `` | — | — |

`` /Script/NavigationSystem.NavigationSystemV1:SetGeometryGatheringMode ``

## `` NavigationSystemV1:SetMaxSimultaneousTileGenerationJobsCount ``

ограничивает количество одновременно исполняемых задач генерации плиток NavMesh до указанного значения.
    @param MaxNumberOfJobs устанавливается равным не менее 1. Использовать эту функцию для приостановки генерации NavMesh нельзя

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaxNumberOfJobs `` | `` int32 `` | — | — |

`` /Script/NavigationSystem.NavigationSystemV1:SetMaxSimultaneousTileGenerationJobsCount ``

## `` NavigationSystemV1:UnregisterNavigationInvoker ``

Удаляет указанный актор из списка активных элементов принудительного действия навигации.
    @see Дополнительная информация приведена в RegisterNavigationInvoker

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Invoker `` | `` AActor* `` | — | — |

`` /Script/NavigationSystem.NavigationSystemV1:UnregisterNavigationInvoker ``

## `` OnNavDataGenericEvent__DelegateSignature ``

Delegate to let interested parties know that Nav Data has been registered

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NavData `` | `` ANavigationData* `` | — | — |

`` /Script/NavigationSystem.OnNavDataGenericEvent__DelegateSignature ``

## `` OnNavigationPathUpdated__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AffectedPath `` | `` UNavigationPath* `` | — | — |
| `` PathEvent `` | `` TEnumAsByte<ENavPathEvent::Type> `` | — | — |

`` /Script/NavigationSystem.OnNavigationPathUpdated__DelegateSignature ``

## `` RecastNavMesh:K2_ReplaceAreaInTileBounds ``

@return true, если затронут какой-либо полигон/ссылка

Результат — `` bool ``.

Категория — NavMesh.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Bounds `` | `` FBox `` | — | — |
| `` OldArea `` | `` TSubclassOf<UNavArea> `` | — | — |
| `` NewArea `` | `` TSubclassOf<UNavArea> `` | — | — |
| `` ReplaceLinks `` | `` bool `` | — | `` true `` |

`` /Script/NavigationSystem.RecastNavMesh:K2_ReplaceAreaInTileBounds ``

## `` SplineNavModifierComponent:UpdateNavigationWithComponentData ``

Пересчитывает границы, затем повторно рассчитывает области NavModifierVolumes и заново размечает навигационную сетку.
Отключите UpdateNavDataOnSplineChange и используйте эту функцию для ручного обновления, если сплайн или навигационная сетка слишком большие для быстрой обработки обновлений.

Ничего не делает в сборках, созданных не в редакторе

Результат — `` void ``.

Категория — Navigation.

Флаги — Final, Native, Private.

`` /Script/NavigationSystem.SplineNavModifierComponent:UpdateNavigationWithComponentData ``

