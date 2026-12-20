# GameplayTasks

[Все модули](README.md)

## `` GameplayTask:EndTask ``

Вызывается явно для завершения задачи (как правило, инициируется самой задачей). Вызывает OnDestroy.
    @NOTE: перед отправкой делегатов "по завершении" необходимо использовать EndTask.
    Если этого не сделать, задача останется в "активном" состоянии, даже если приёмники событий
    считают, что она уже "завершена"

Результат — `` void ``.

Категория — GameplayTasks.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GameplayTasks.GameplayTask:EndTask ``

## `` GameplayTask:GenericGameplayTaskDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/GameplayTasks.GameplayTask:GenericGameplayTaskDelegate__DelegateSignature ``

## `` GameplayTask:ReadyForActivation ``

Вызывается для инициирования фактической задачи после настройки делегатов

Результат — `` void ``.

Категория — Gameplay Tasks.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GameplayTasks.GameplayTask:ReadyForActivation ``

## `` GameplayTaskSpawnActorDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SpawnedActor `` | `` AActor* `` | — | — |

`` /Script/GameplayTasks.GameplayTaskSpawnActorDelegate__DelegateSignature ``

## `` GameplayTask_ClaimResource:ClaimResource ``

В метаданных движка назначение этой функции не описано.

Результат — `` UGameplayTask_ClaimResource* ``.

Категория — AI|Tasks.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTaskOwner `` | `` TScriptInterface<IGameplayTaskOwnerInterface> `` | — | — |
| `` ResourceClass `` | `` TSubclassOf<UGameplayTaskResource> `` | — | — |
| `` Priority `` | `` uint8 `` | const | `` 192 `` |
| `` TaskInstanceName `` | `` FName `` | const | `` None `` |

`` /Script/GameplayTasks.GameplayTask_ClaimResource:ClaimResource ``

## `` GameplayTask_ClaimResource:ClaimResources ``

В метаданных движка назначение этой функции не описано.

Результат — `` UGameplayTask_ClaimResource* ``.

Категория — AI|Tasks.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTaskOwner `` | `` TScriptInterface<IGameplayTaskOwnerInterface> `` | — | — |
| `` ResourceClasses `` | `` TArray<TSubclassOf<UGameplayTaskResource> > `` | — | — |
| `` Priority `` | `` uint8 `` | const | `` 192 `` |
| `` TaskInstanceName `` | `` FName `` | const | `` None `` |

`` /Script/GameplayTasks.GameplayTask_ClaimResource:ClaimResources ``

## `` GameplayTask_SpawnActor:BeginSpawningActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — GameplayTasks.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` SpawnedActor `` | `` AActor* `` | out | — |

`` /Script/GameplayTasks.GameplayTask_SpawnActor:BeginSpawningActor ``

## `` GameplayTask_SpawnActor:FinishSpawningActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — GameplayTasks.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` SpawnedActor `` | `` AActor* `` | — | — |

`` /Script/GameplayTasks.GameplayTask_SpawnActor:FinishSpawningActor ``

## `` GameplayTask_SpawnActor:SpawnActor ``

Создать новый актор в сетевом центре (на сервере)

Результат — `` UGameplayTask_SpawnActor* ``.

Категория — GameplayTasks.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TaskOwner `` | `` TScriptInterface<IGameplayTaskOwnerInterface> `` | — | — |
| `` SpawnLocation `` | `` FVector `` | — | — |
| `` SpawnRotation `` | `` FRotator `` | — | — |
| `` Class `` | `` TSubclassOf<AActor> `` | — | — |
| `` bSpawnOnlyOnAuthority `` | `` bool `` | — | `` false `` |

`` /Script/GameplayTasks.GameplayTask_SpawnActor:SpawnActor ``

## `` GameplayTask_TimeLimitedExecution:TaskFinishDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/GameplayTasks.GameplayTask_TimeLimitedExecution:TaskFinishDelegate__DelegateSignature ``

## `` GameplayTask_WaitDelay:TaskDelayDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/GameplayTasks.GameplayTask_WaitDelay:TaskDelayDelegate__DelegateSignature ``

## `` GameplayTask_WaitDelay:TaskWaitDelay ``

Ждать указанное время. Эта функция работает так же, как стандартный узел задержки.

Результат — `` UGameplayTask_WaitDelay* ``.

Категория — GameplayTasks.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TaskOwner `` | `` TScriptInterface<IGameplayTaskOwnerInterface> `` | — | — |
| `` Time `` | `` float `` | — | — |
| `` Priority `` | `` uint8 `` | const | `` 192 `` |

`` /Script/GameplayTasks.GameplayTask_WaitDelay:TaskWaitDelay ``

## `` GameplayTasksComponent:K2_RunGameplayTask ``

В метаданных движка назначение этой функции не описано.

Результат — `` EGameplayTaskRunResult ``.

Категория — Gameplay Tasks.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TaskOwner `` | `` TScriptInterface<IGameplayTaskOwnerInterface> `` | — | — |
| `` Task `` | `` UGameplayTask* `` | — | — |
| `` Priority `` | `` uint8 `` | — | — |
| `` AdditionalRequiredResources `` | `` TArray<TSubclassOf<UGameplayTaskResource> > `` | — | — |
| `` AdditionalClaimedResources `` | `` TArray<TSubclassOf<UGameplayTaskResource> > `` | — | — |

`` /Script/GameplayTasks.GameplayTasksComponent:K2_RunGameplayTask ``

## `` GameplayTasksComponent:OnRep_SimulatedTasks ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/GameplayTasks.GameplayTasksComponent:OnRep_SimulatedTasks ``

## `` OnClaimedResourcesChangeSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewlyClaimed `` | `` FGameplayResourceSet `` | — | — |
| `` FreshlyReleased `` | `` FGameplayResourceSet `` | — | — |

`` /Script/GameplayTasks.OnClaimedResourcesChangeSignature__DelegateSignature ``

