# AIModule

[Все модули](README.md)

## `` AIAsyncTaskBlueprintProxy:OnMoveCompleted ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RequestID `` | `` FAIRequestID `` | — | — |
| `` MovementResult `` | `` TEnumAsByte<EPathFollowingResult::Type> `` | — | — |

`` /Script/AIModule.AIAsyncTaskBlueprintProxy:OnMoveCompleted ``

## `` AIBlueprintHelperLibrary:CreateMoveToProxyObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAIAsyncTaskBlueprintProxy* ``.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Pawn `` | `` APawn* `` | — | — |
| `` Destination `` | `` FVector `` | — | — |
| `` TargetActor `` | `` AActor* `` | — | `` None `` |
| `` AcceptanceRadius `` | `` float `` | — | `` 5.000000 `` |
| `` bStopOnOverlap `` | `` bool `` | — | `` false `` |

`` /Script/AIModule.AIBlueprintHelperLibrary:CreateMoveToProxyObject ``

## `` AIBlueprintHelperLibrary:GetAIController ``

Конкретный принцип работы: если прошедший актор является пешкой, то эта функция извлекает
приведение контроллера пешки к AIController. Иначе функция возвращает приведение актора к контроллеру ИИ.

Результат — `` AAIController* ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlledActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:GetAIController ``

## `` AIBlueprintHelperLibrary:GetBlackboard ``

В метаданных движка назначение этой функции не описано.

Результат — `` UBlackboardComponent* ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Target `` | `` AActor* `` | — | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:GetBlackboard ``

## `` AIBlueprintHelperLibrary:GetCurrentPath ``

Возвращает НОВЫЙ ПОЛЬЗОВАТЕЛЬСКИЙ ОБЪЕКТ, являющийся КОПИЕЙ навигационного пути, используемого сейчас данным контроллером.
    Результат в виде копии значит, что невозможно повлиять на путь,
 по которому следует агент, посредством манипулирования полученным путём.
    Если необходим только массив точек пути, используйте GetCurrentPathPoints.

Результат — `` UNavigationPath* ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Controller `` | `` AController* `` | — | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:GetCurrentPath ``

## `` AIBlueprintHelperLibrary:GetCurrentPathIndex ``

Возвращает индекс пути, на котором в данный момент находится данный контроллер. Возвращает INDEX_NONE при отсутствии пути.

Результат — `` int32 ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Controller `` | `` AController* `` | const | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:GetCurrentPathIndex ``

## `` AIBlueprintHelperLibrary:GetCurrentPathPoints ``

Возвращает массив точек навигационного пути, которые использует данный контроллер.

Результат — `` TArray<FVector> ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Controller `` | `` AController* `` | — | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:GetCurrentPathPoints ``

## `` AIBlueprintHelperLibrary:GetNextNavLinkIndex ``

Возврат индекса пути следующей навигационной ссылки на текущий путь данного контроллера. Возвращает INDEX_NONE при отсутствии пути или входящей навигационной ссылки.

Результат — `` int32 ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Controller `` | `` AController* `` | const | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:GetNextNavLinkIndex ``

## `` AIBlueprintHelperLibrary:IsValidAIDirection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectionVector `` | `` FVector `` | — | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:IsValidAIDirection ``

## `` AIBlueprintHelperLibrary:IsValidAILocation ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Location `` | `` FVector `` | — | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:IsValidAILocation ``

## `` AIBlueprintHelperLibrary:IsValidAIRotation ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Rotation `` | `` FRotator `` | — | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:IsValidAIRotation ``

## `` AIBlueprintHelperLibrary:LockAIResourcesWithAnimation ``

Блокирует указанные ресурсы ИИ анимированной пешки

Результат — `` void ``.

Категория — Animation.

Флаги — Final, RequiredAPI, BlueprintAuthorityOnly, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimInstance `` | `` UAnimInstance* `` | — | — |
| `` bLockMovement `` | `` bool `` | — | — |
| `` LockAILogic `` | `` bool `` | — | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:LockAIResourcesWithAnimation ``

## `` AIBlueprintHelperLibrary:SendAIMessage ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Target `` | `` APawn* `` | — | — |
| `` Message `` | `` FName `` | — | — |
| `` MessageSource `` | `` UObject* `` | — | — |
| `` bSuccess `` | `` bool `` | — | `` true `` |

`` /Script/AIModule.AIBlueprintHelperLibrary:SendAIMessage ``

## `` AIBlueprintHelperLibrary:SimpleMoveToActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Controller `` | `` AController* `` | — | — |
| `` Goal `` | `` AActor* `` | const | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:SimpleMoveToActor ``

## `` AIBlueprintHelperLibrary:SimpleMoveToLocation ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Controller `` | `` AController* `` | — | — |
| `` Goal `` | `` FVector `` | out, reference, const | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:SimpleMoveToLocation ``

## `` AIBlueprintHelperLibrary:SpawnAIFromClass ``

Создаёт агент с ИИ данного класса. Для PawnClass должен быть задан AIController,
чтобы функция также могла создать контроллер.
@param Если задан параметр BehaviorTree, и функция успешно создала
     контроллер ИИ, такой ресурс BehaviorTree будет приписан к контроллеру ИИ
     и запущен.
@param Владелец позволяет создавать ИИ на более низком, а не на
      постоянном уровне (по умолчанию).

Результат — `` APawn* ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PawnClass `` | `` TSubclassOf<APawn> `` | — | — |
| `` BehaviorTree `` | `` UBehaviorTree* `` | — | — |
| `` Location `` | `` FVector `` | — | — |
| `` Rotation `` | `` FRotator `` | — | — |
| `` bNoCollisionFail `` | `` bool `` | — | `` false `` |
| `` Owner `` | `` AActor* `` | — | `` None `` |

`` /Script/AIModule.AIBlueprintHelperLibrary:SpawnAIFromClass ``

## `` AIBlueprintHelperLibrary:UnlockAIResourcesWithAnimation ``

Разблокирует указанные ресурсы ИИ анимированной пешки. Разблокирует только заблокированные ресурсы с анимацией

Результат — `` void ``.

Категория — Animation.

Флаги — Final, RequiredAPI, BlueprintAuthorityOnly, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimInstance `` | `` UAnimInstance* `` | — | — |
| `` bUnlockMovement `` | `` bool `` | — | — |
| `` UnlockAILogic `` | `` bool `` | — | — |

`` /Script/AIModule.AIBlueprintHelperLibrary:UnlockAIResourcesWithAnimation ``

## `` AIController:ClaimTaskResource ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Tasks.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ResourceClass `` | `` TSubclassOf<UGameplayTaskResource> `` | — | — |

`` /Script/AIModule.AIController:ClaimTaskResource ``

## `` AIController:GetAIPerceptionComponent ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAIPerceptionComponent* ``.

Категория — AI|Perception.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/AIModule.AIController:GetAIPerceptionComponent ``

## `` AIController:GetFocalPoint ``

Получить окончательную позицию, которую должен отслеживать контроллер.

Результат — `` FVector ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.AIController:GetFocalPoint ``

## `` AIController:GetFocalPointOnActor ``

Получить точку фокусировки указанного актора, на которой должен сфокусироваться данный контроллер.

Результат — `` FVector ``.

Категория — AI.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | const | — |

`` /Script/AIModule.AIController:GetFocalPointOnActor ``

## `` AIController:GetFocusActor ``

Выдать сфокусированный актор.

Результат — `` AActor* ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.AIController:GetFocusActor ``

## `` AIController:GetImmediateMoveDestination ``

Возвращает положение конца текущего отрезка пути.

Результат — `` FVector ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.AIController:GetImmediateMoveDestination ``

## `` AIController:GetMoveStatus ``

Возвращает статус следования по пути

Результат — `` TEnumAsByte<EPathFollowingStatus::Type> ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.AIController:GetMoveStatus ``

## `` AIController:GetPathFollowingComponent ``

Возвращает подобъект PathFollowingComponent *

Результат — `` UPathFollowingComponent* ``.

Категория — AI|Navigation.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.AIController:GetPathFollowingComponent ``

## `` AIController:HasPartialPath ``

Возвращает значение "true", если текущий путь PathFollowingComponent является частичным (не доходит до нужного места назначения).

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.AIController:HasPartialPath ``

## `` AIController:K2_ClearFocus ``

Сбрасывает фокус, а также в результате сбрасывает FocalPoint

Результат — `` void ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AIModule.AIController:K2_ClearFocus ``

## `` AIController:K2_SetFocalPoint ``

Задать позицию, на которую должен смотреть контроллер.

Результат — `` void ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FP `` | `` FVector `` | — | — |

`` /Script/AIModule.AIController:K2_SetFocalPoint ``

## `` AIController:K2_SetFocus ``

Устанавливает фокус для актора, а также в результате устанавливает FocalPoint.

Результат — `` void ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFocus `` | `` AActor* `` | — | — |

`` /Script/AIModule.AIController:K2_SetFocus ``

## `` AIController:MoveToActor ``

Инициирует переход ИИ к указанному целевому актору (назначение будет постоянно обновляться), прерывая следование по всем активным путям
@param AcceptanceRadius — завершить перемещение, когда пешка окажется достаточно близко
@param bStopOnOverlap — добавить радиус пешки к AcceptanceRadius
@param bUsePathfinding — использовать навигационные данные для расчёта пути (иначе будет двигаться по прямой)
@param bCanStrafe — установить флаг, связанный с фокусом: bAllowStrafe
@param FilterClass — навигационный фильтр для корректировки пути. Если фильтр не указан, будет использоваться DefaultNavigationFilterClass
@param bAllowPartialPath — использовать неполный путь, если цель не может быть достигнута
    @note AcceptanceRadius — имеет значение по умолчанию или –1, если синтаксический анализатор заголовков не смог распознать UPathFollowingComponent::DefaultAcceptanceRadius

Результат — `` TEnumAsByte<EPathFollowingRequestResult::Type> ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Goal `` | `` AActor* `` | — | — |
| `` AcceptanceRadius `` | `` float `` | — | `` -1.000000 `` |
| `` bStopOnOverlap `` | `` bool `` | — | `` true `` |
| `` bUsePathfinding `` | `` bool `` | — | `` true `` |
| `` bCanStrafe `` | `` bool `` | — | `` true `` |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | `` None `` |
| `` bAllowPartialPath `` | `` bool `` | — | `` true `` |

`` /Script/AIModule.AIController:MoveToActor ``

## `` AIController:MoveToLocation ``

Инициирует переход ИИ к указанному месту назначения, прерывая следование по всем активным путям
@param AcceptanceRadius — завершить перемещение, когда пешка окажется достаточно близко
@param bStopOnOverlap — добавить радиус пешки к AcceptanceRadius
@param bUsePathfinding — использовать навигационные данные для расчёта пути (иначе будет двигаться по прямой)
@param bProjectDestinationToNavigation — проецировать местоположение на навигационные данные перед их использованием
@param bCanStrafe — установить флаг, связанный с фокусом: bAllowStrafe
@param FilterClass — навигационный фильтр для корректировки пути. Если фильтр не указан, будет использоваться DefaultNavigationFilterClass
@param bAllowPartialPath — использовать неполный путь, если цель не может быть достигнута
    @note AcceptanceRadius — имеет значение по умолчанию или –1, если синтаксический анализатор заголовков не смог распознать UPathFollowingComponent::DefaultAcceptanceRadius

Результат — `` TEnumAsByte<EPathFollowingRequestResult::Type> ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Dest `` | `` FVector `` | out, reference, const | — |
| `` AcceptanceRadius `` | `` float `` | — | `` -1.000000 `` |
| `` bStopOnOverlap `` | `` bool `` | — | `` true `` |
| `` bUsePathfinding `` | `` bool `` | — | `` true `` |
| `` bProjectDestinationToNavigation `` | `` bool `` | — | `` false `` |
| `` bCanStrafe `` | `` bool `` | — | `` true `` |
| `` FilterClass `` | `` TSubclassOf<UNavigationQueryFilter> `` | — | `` None `` |
| `` bAllowPartialPath `` | `` bool `` | — | `` true `` |

`` /Script/AIModule.AIController:MoveToLocation ``

## `` AIController:OnGameplayTaskResourcesClaimed ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewlyClaimed `` | `` FGameplayResourceSet `` | — | — |
| `` FreshlyReleased `` | `` FGameplayResourceSet `` | — | — |

`` /Script/AIModule.AIController:OnGameplayTaskResourcesClaimed ``

## `` AIController:OnUsingBlackBoard ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlackboardComp `` | `` UBlackboardComponent* `` | — | — |
| `` BlackboardAsset `` | `` UBlackboardData* `` | — | — |

`` /Script/AIModule.AIController:OnUsingBlackBoard ``

## `` AIController:RunBehaviorTree ``

Запускает выполнение дерева поведения.

Результат — `` bool ``.

Категория — AI.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BTAsset `` | `` UBehaviorTree* `` | — | — |

`` /Script/AIModule.AIController:RunBehaviorTree ``

## `` AIController:SetMoveBlockDetection ``

Обновляет состояние обнаружения блокировки перемещения.

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnable `` | `` bool `` | — | — |

`` /Script/AIModule.AIController:SetMoveBlockDetection ``

## `` AIController:SetPathFollowingComponent ``

Имейте в виду, с помощью данной функции не осуществляется перенос состояния с соблюдением пути.
    Предназначается для вызова в рамках процесса инициализации/настройки

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewPFComponent `` | `` UPathFollowingComponent* `` | — | — |

`` /Script/AIModule.AIController:SetPathFollowingComponent ``

## `` AIController:UnclaimTaskResource ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Tasks.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ResourceClass `` | `` TSubclassOf<UGameplayTaskResource> `` | — | — |

`` /Script/AIModule.AIController:UnclaimTaskResource ``

## `` AIController:UseBlackboard ``

Даёт задачу ИИ использовать указанный ресурс информационной доски и создаёт компонент информационной доски, если он ещё не существует.
@param       BlackboardAsset                 Используемый ресурс информационной доски.
@param       BlackboardComponent             Компонент информационной доски, используемый или созданный для работы с переданным ресурсом информационной доски.
@return true, если связывание ресурса информационной доски с компонентом информационной доски успешно выполнено.

Результат — `` bool ``.

Категория — AI.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlackboardAsset `` | `` UBlackboardData* `` | — | — |
| `` BlackboardComponent `` | `` UBlackboardComponent* `` | out | — |

`` /Script/AIModule.AIController:UseBlackboard ``

## `` AIMoveCompletedSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RequestID `` | `` FAIRequestID `` | — | — |
| `` Result `` | `` TEnumAsByte<EPathFollowingResult::Type> `` | — | — |

`` /Script/AIModule.AIMoveCompletedSignature__DelegateSignature ``

## `` AIPerceptionComponent:ForgetAll ``

в основном очищает PerceptualData, что приводит к потере всех предыдущих восприятий

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AIModule.AIPerceptionComponent:ForgetAll ``

## `` AIPerceptionComponent:GetActorsPerception ``

Извлекает всё, что удалось обнаружить о данном акторе

Результат — `` bool ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` Info `` | `` FActorPerceptionBlueprintInfo `` | out | — |

`` /Script/AIModule.AIPerceptionComponent:GetActorsPerception ``

## `` AIPerceptionComponent:GetCurrentlyPerceivedActors ``

Если параметру SenseToUse присвоено значение none, выводятся данные обо всех воспринимаемых акторах

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SenseToUse `` | `` TSubclassOf<UAISense> `` | — | — |
| `` OutActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/AIModule.AIPerceptionComponent:GetCurrentlyPerceivedActors ``

## `` AIPerceptionComponent:GetKnownPerceivedActors ``

Если параметр SenseToUse имеет значение "none", выводятся данные обо всех когда-либо распознававшихся (и ещё не забытых) акторах

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SenseToUse `` | `` TSubclassOf<UAISense> `` | — | — |
| `` OutActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/AIModule.AIPerceptionComponent:GetKnownPerceivedActors ``

## `` AIPerceptionComponent:GetPerceivedHostileActors ``

Интерфейс Blueprint

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/AIModule.AIPerceptionComponent:GetPerceivedHostileActors ``

## `` AIPerceptionComponent:GetPerceivedHostileActorsBySense ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SenseToUse `` | `` TSubclassOf<UAISense> `` | const | — |
| `` OutActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/AIModule.AIPerceptionComponent:GetPerceivedHostileActorsBySense ``

## `` AIPerceptionComponent:IsSenseEnabled ``

Возвращает, если чувство активно. Учтите, что эта функция работает только в том случае, если заданное чувство
 уже настроено для этого экземпляра компонента

Результат — `` bool ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SenseClass `` | `` TSubclassOf<UAISense> `` | — | — |

`` /Script/AIModule.AIPerceptionComponent:IsSenseEnabled ``

## `` AIPerceptionComponent:OnOwnerEndPlay ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` EndPlayReason `` | `` TEnumAsByte<EEndPlayReason::Type> `` | — | — |

`` /Script/AIModule.AIPerceptionComponent:OnOwnerEndPlay ``

## `` AIPerceptionComponent:RequestStimuliListenerUpdate ``

Уведомляет AIPerceptionSystem о необходимости обновить свойства этого "слушателя стимулов"

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AIModule.AIPerceptionComponent:RequestStimuliListenerUpdate ``

## `` AIPerceptionComponent:SetSenseEnabled ``

Учтите, что эта функция работает только в том случае, если заданное чувство уже настроено для
 этого экземпляра компонента

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SenseClass `` | `` TSubclassOf<UAISense> `` | — | — |
| `` bEnable `` | `` bool `` | const | — |

`` /Script/AIModule.AIPerceptionComponent:SetSenseEnabled ``

## `` AIPerceptionStimuliSourceComponent:RegisterForSense ``

Регистрирует актора-владельца в качестве источника указанного класса чувств

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SenseClass `` | `` TSubclassOf<UAISense> `` | — | — |

`` /Script/AIModule.AIPerceptionStimuliSourceComponent:RegisterForSense ``

## `` AIPerceptionStimuliSourceComponent:RegisterWithPerceptionSystem ``

Регистрирует актора-владельца как источник стимулов для чувств, указанных в RegisterAsSourceForSenses.
    Обратите внимание: это не обязательно, если bAutoRegisterAsSource == true

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AIModule.AIPerceptionStimuliSourceComponent:RegisterWithPerceptionSystem ``

## `` AIPerceptionStimuliSourceComponent:UnregisterFromPerceptionSystem ``

Отмена актора-владельца в качестве источника стимулов чувств

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AIModule.AIPerceptionStimuliSourceComponent:UnregisterFromPerceptionSystem ``

## `` AIPerceptionStimuliSourceComponent:UnregisterFromSense ``

Удаление актора-владельца из списка источников указанного класса чувств

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SenseClass `` | `` TSubclassOf<UAISense> `` | — | — |

`` /Script/AIModule.AIPerceptionStimuliSourceComponent:UnregisterFromSense ``

## `` AIPerceptionSystem:GetSenseClassForStimulus ``

В метаданных движка назначение этой функции не описано.

Результат — `` TSubclassOf<UAISense> ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Stimulus `` | `` FAIStimulus `` | out, reference, const | — |

`` /Script/AIModule.AIPerceptionSystem:GetSenseClassForStimulus ``

## `` AIPerceptionSystem:OnPerceptionStimuliSourceEndPlay ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` EndPlayReason `` | `` TEnumAsByte<EEndPlayReason::Type> `` | — | — |

`` /Script/AIModule.AIPerceptionSystem:OnPerceptionStimuliSourceEndPlay ``

## `` AIPerceptionSystem:RegisterPerceptionStimuliSource ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Sense `` | `` TSubclassOf<UAISense> `` | — | — |
| `` Target `` | `` AActor* `` | — | — |

`` /Script/AIModule.AIPerceptionSystem:RegisterPerceptionStimuliSource ``

## `` AIPerceptionSystem:ReportEvent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PerceptionEvent `` | `` UAISenseEvent* `` | — | — |

`` /Script/AIModule.AIPerceptionSystem:ReportEvent ``

## `` AIPerceptionSystem:ReportPerceptionEvent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PerceptionEvent `` | `` UAISenseEvent* `` | — | — |

`` /Script/AIModule.AIPerceptionSystem:ReportPerceptionEvent ``

## `` AISense_Blueprint:GetAllListenerActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ListenerActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/AIModule.AISense_Blueprint:GetAllListenerActors ``

## `` AISense_Blueprint:GetAllListenerComponents ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ListenerComponents `` | `` TArray<UAIPerceptionComponent*> `` | out | — |

`` /Script/AIModule.AISense_Blueprint:GetAllListenerComponents ``

## `` AISense_Blueprint:K2_OnNewPawn ``

Вызывается, когда экземпляр чувства получает уведомление о новой, только что созданной пешке

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewPawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.AISense_Blueprint:K2_OnNewPawn ``

## `` AISense_Blueprint:OnListenerRegistered ``

@param PerceptionComponent является для ActorListener экземпляром AIPerceptionComponent

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorListener `` | `` AActor* `` | — | — |
| `` PerceptionComponent `` | `` UAIPerceptionComponent* `` | — | — |

`` /Script/AIModule.AISense_Blueprint:OnListenerRegistered ``

## `` AISense_Blueprint:OnListenerUnregistered ``

вызывается при отвязке слушателя от данного чувства. Чаще всего вызывается в связи со смертью актора
    @param PerceptionComponent является экземпляром AIPerceptionComponent слушателя ActorListener

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorListener `` | `` AActor* `` | — | — |
| `` PerceptionComponent `` | `` UAIPerceptionComponent* `` | — | — |

`` /Script/AIModule.AISense_Blueprint:OnListenerUnregistered ``

## `` AISense_Blueprint:OnListenerUpdated ``

@param PerceptionComponent является для ActorListener экземпляром AIPerceptionComponent

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorListener `` | `` AActor* `` | — | — |
| `` PerceptionComponent `` | `` UAIPerceptionComponent* `` | — | — |

`` /Script/AIModule.AISense_Blueprint:OnListenerUpdated ``

## `` AISense_Blueprint:OnUpdate ``

возвращает запрошенное количество времени, которое должно пройти до следующего кадра.
    Вернуть 0, чтобы получать обновление с каждым кадром (ОСТОРОЖНО! При этом снижается производительность.)

Результат — `` float ``.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EventsToProcess `` | `` TArray<UAISenseEvent*> `` | out, reference, const | — |

`` /Script/AIModule.AISense_Blueprint:OnUpdate ``

## `` AISense_Damage:ReportDamageEvent ``

В момент, когда произойдёт событие, в качестве EventLocation будет сообщено местоположение инициатора

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` DamagedActor `` | `` AActor* `` | — | — |
| `` Instigator `` | `` AActor* `` | — | — |
| `` DamageAmount `` | `` float `` | — | — |
| `` EventLocation `` | `` FVector `` | — | — |
| `` HitLocation `` | `` FVector `` | — | — |
| `` Tag `` | `` FName `` | — | `` None `` |

`` /Script/AIModule.AISense_Damage:ReportDamageEvent ``

## `` AISense_Hearing:ReportNoiseEvent ``

Сообщить о событии шума.

@param NoiseLocation Расположение шума.
@param Loudness Громкость шума. Если значение MaxRange отличается от нуля, изменяет MaxRange, иначе — изменяет квадрат дальности действия датчика.
@param Instigator Актор, инициировавший шум.
@param MaxRange Макс. дальность распространения звука, умноженная на громкость. Значения <= 0 означают отсутствие ограничения (при этом всё равно ограничена дальность слуховой способности слушателя).
@param Tag Идентификатор события.

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` NoiseLocation `` | `` FVector `` | — | — |
| `` Loudness `` | `` float `` | — | `` 1.000000 `` |
| `` Instigator `` | `` AActor* `` | — | `` None `` |
| `` MaxRange `` | `` float `` | — | `` 0.000000 `` |
| `` Tag `` | `` FName `` | — | `` None `` |

`` /Script/AIModule.AISense_Hearing:ReportNoiseEvent ``

## `` AISense_Prediction:RequestControllerPredictionEvent ``

Требует от системы восприятия предоставления запросчику прогнозируемого местоположения PredictedActor через PredictionTime секунд
    Местоположение прогнозируется на основе текущего местоположения и скорости перемещения PredicterActor

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Requestor `` | `` AAIController* `` | — | — |
| `` PredictedActor `` | `` AActor* `` | — | — |
| `` PredictionTime `` | `` float `` | — | — |

`` /Script/AIModule.AISense_Prediction:RequestControllerPredictionEvent ``

## `` AISense_Prediction:RequestPawnPredictionEvent ``

Требует от системы восприятия предоставления запросчику прогнозируемого местоположения PredictedActor через PredictionTime секунд
    Местоположение прогнозируется на основе текущего местоположения и скорости перемещения PredicterActor

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Requestor `` | `` APawn* `` | — | — |
| `` PredictedActor `` | `` AActor* `` | — | — |
| `` PredictionTime `` | `` float `` | — | — |

`` /Script/AIModule.AISense_Prediction:RequestPawnPredictionEvent ``

## `` AISense_Touch:ReportTouchEvent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Perception.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` TouchReceiver `` | `` AActor* `` | — | — |
| `` OtherActor `` | `` AActor* `` | — | — |
| `` Location `` | `` FVector `` | — | — |

`` /Script/AIModule.AISense_Touch:ReportTouchEvent ``

## `` AISystem:AIIgnorePlayers ``

жульничает

Результат — `` void ``.

Флаги — RequiredAPI, Exec, Native, Public.

`` /Script/AIModule.AISystem:AIIgnorePlayers ``

## `` AISystem:AILoggingVerbose ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Exec, Native, Public.

`` /Script/AIModule.AISystem:AILoggingVerbose ``

## `` AITask_MoveTo:AIMoveTo ``

Переместиться в определённое место или к актору
@param ProjectGoalOnNavigation Попытаться переместить цель на поверхность навигации до запроса перемещения, сбой — при невозможности это сделать.
@param RequireNavigableEndLocation Установить "Нет", чтобы разрешить отслеживать запрос, даже если поверхность навигации в целевом местоположении не будет найдена.

Результат — `` UAITask_MoveTo* ``.

Категория — AI|Tasks.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Controller `` | `` AAIController* `` | — | — |
| `` GoalLocation `` | `` FVector `` | — | — |
| `` GoalActor `` | `` AActor* `` | — | `` None `` |
| `` AcceptanceRadius `` | `` float `` | — | `` -1.000000 `` |
| `` StopOnOverlap `` | `` TEnumAsByte<EAIOptionFlag::Type> `` | — | `` Default `` |
| `` AcceptPartialPath `` | `` TEnumAsByte<EAIOptionFlag::Type> `` | — | `` Default `` |
| `` bUsePathfinding `` | `` bool `` | — | `` true `` |
| `` bLockAILogic `` | `` bool `` | — | `` true `` |
| `` bUseContinuousGoalTracking `` | `` bool `` | — | `` false `` |
| `` ProjectGoalOnNavigation `` | `` TEnumAsByte<EAIOptionFlag::Type> `` | — | `` Default `` |
| `` RequireNavigableEndLocation `` | `` TEnumAsByte<EAIOptionFlag::Type> `` | — | `` Default `` |

`` /Script/AIModule.AITask_MoveTo:AIMoveTo ``

## `` AITask_RunEQS:RunEQS ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAITask_RunEQS* ``.

Категория — AI|Tasks.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Controller `` | `` AAIController* `` | — | — |
| `` QueryTemplate `` | `` UEnvQuery* `` | — | — |

`` /Script/AIModule.AITask_RunEQS:RunEQS ``

## `` ActorPerceptionForgetUpdatedDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/AIModule.ActorPerceptionForgetUpdatedDelegate__DelegateSignature ``

## `` ActorPerceptionInfoUpdatedDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateInfo `` | `` FActorPerceptionUpdateInfo `` | out, reference, const | — |

`` /Script/AIModule.ActorPerceptionInfoUpdatedDelegate__DelegateSignature ``

## `` ActorPerceptionUpdatedDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` Stimulus `` | `` FAIStimulus `` | — | — |

`` /Script/AIModule.ActorPerceptionUpdatedDelegate__DelegateSignature ``

## `` BTDecorator_BlueprintBase:IsDecoratorExecutionActive ``

проверить принадлежность декоратора к активной в данный момент ветви

Результат — `` bool ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.BTDecorator_BlueprintBase:IsDecoratorExecutionActive ``

## `` BTDecorator_BlueprintBase:IsDecoratorObserverActive ``

проверить текущую активность зрителя декоратора

Результат — `` bool ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.BTDecorator_BlueprintBase:IsDecoratorObserverActive ``

## `` BTDecorator_BlueprintBase:PerformConditionCheck ``

Вызывается при проверке возможности исполнения базового узла, должна вызвать FinishConditionCheck
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` bool ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:PerformConditionCheck ``

## `` BTDecorator_BlueprintBase:PerformConditionCheckAI ``

Альтернативная версия ИИ параметра ReceiveConditionCheck
    @see Подробнее см. в описании ReceiveConditionCheck
    @Note Обратите внимание: если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` bool ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:PerformConditionCheckAI ``

## `` BTDecorator_BlueprintBase:ReceiveExecutionFinish ``

Вызывается, когда заканчивается исполнение базового узла
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |
| `` NodeResult `` | `` TEnumAsByte<EBTNodeResult::Type> `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:ReceiveExecutionFinish ``

## `` BTDecorator_BlueprintBase:ReceiveExecutionFinishAI ``

Альтернативная версия ИИ параметра ReceiveExecutionFinish
    @see Подробнее см. ReceiveExecutionFinish
    @Note Обратите внимание: если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |
| `` NodeResult `` | `` TEnumAsByte<EBTNodeResult::Type> `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:ReceiveExecutionFinishAI ``

## `` BTDecorator_BlueprintBase:ReceiveExecutionStart ``

Вызывается по исполнении базового узла
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:ReceiveExecutionStart ``

## `` BTDecorator_BlueprintBase:ReceiveExecutionStartAI ``

Альтернативная версия ИИ параметра ReceiveExecutionStart
    @see Подробнее см. ReceiveExecutionStart
    @Note Обратите внимание: если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:ReceiveExecutionStartAI ``

## `` BTDecorator_BlueprintBase:ReceiveObserverActivated ``

вызывается, когда активируется наблюдатель (контроллер исполнения)
    @Note Обратите внимание: если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:ReceiveObserverActivated ``

## `` BTDecorator_BlueprintBase:ReceiveObserverActivatedAI ``

Альтернативная версия ИИ параметра ReceiveObserverActivated
    @see Подробнее см. ReceiveObserverActivated
    @Note Обратите внимание: если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:ReceiveObserverActivatedAI ``

## `` BTDecorator_BlueprintBase:ReceiveObserverDeactivated ``

вызывается, когда деактивируется наблюдатель (контроллер исполнения)
    @Note Обратите внимание: если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:ReceiveObserverDeactivated ``

## `` BTDecorator_BlueprintBase:ReceiveObserverDeactivatedAI ``

Альтернативная версия ИИ параметра ReceiveObserverDeactivated
    @see Подробнее см. ReceiveObserverDeactivated
    @Note Обратите внимание: если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:ReceiveObserverDeactivatedAI ``

## `` BTDecorator_BlueprintBase:ReceiveTick ``

функция такта
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |
| `` DeltaSeconds `` | `` float `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:ReceiveTick ``

## `` BTDecorator_BlueprintBase:ReceiveTickAI ``

Альтернативная версия ИИ параметра ReceiveTick
    @see Подробнее см. в описании ReceiveTick
    @Note Обратите внимание: если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |
| `` DeltaSeconds `` | `` float `` | — | — |

`` /Script/AIModule.BTDecorator_BlueprintBase:ReceiveTickAI ``

## `` BTFunctionLibrary:ClearBlackboardValue ``

Сбрасывает указанное значение на "не задано" в зависимости от типа значений

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:ClearBlackboardValue ``

## `` BTFunctionLibrary:ClearBlackboardValueAsVector ``

(НЕ ПОДДЕРЖИВАЕТСЯ) Вместо этого используйте ClearBlackboardValue

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:ClearBlackboardValueAsVector ``

## `` BTFunctionLibrary:GetBlackboardValueAsActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` AActor* ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsActor ``

## `` BTFunctionLibrary:GetBlackboardValueAsBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsBool ``

## `` BTFunctionLibrary:GetBlackboardValueAsClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UClass* ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsClass ``

## `` BTFunctionLibrary:GetBlackboardValueAsEnum ``

В метаданных движка назначение этой функции не описано.

Результат — `` uint8 ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsEnum ``

## `` BTFunctionLibrary:GetBlackboardValueAsFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsFloat ``

## `` BTFunctionLibrary:GetBlackboardValueAsInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsInt ``

## `` BTFunctionLibrary:GetBlackboardValueAsName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsName ``

## `` BTFunctionLibrary:GetBlackboardValueAsObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsObject ``

## `` BTFunctionLibrary:GetBlackboardValueAsRotator ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRotator ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsRotator ``

## `` BTFunctionLibrary:GetBlackboardValueAsString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsString ``

## `` BTFunctionLibrary:GetBlackboardValueAsVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |

`` /Script/AIModule.BTFunctionLibrary:GetBlackboardValueAsVector ``

## `` BTFunctionLibrary:GetOwnerComponent ``

В метаданных движка назначение этой функции не описано.

Результат — `` UBehaviorTreeComponent* ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:GetOwnerComponent ``

## `` BTFunctionLibrary:GetOwnersBlackboard ``

В метаданных движка назначение этой функции не описано.

Результат — `` UBlackboardComponent* ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:GetOwnersBlackboard ``

## `` BTFunctionLibrary:SetBlackboardValueAsBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |
| `` Value `` | `` bool `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:SetBlackboardValueAsBool ``

## `` BTFunctionLibrary:SetBlackboardValueAsClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |
| `` Value `` | `` UClass* `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:SetBlackboardValueAsClass ``

## `` BTFunctionLibrary:SetBlackboardValueAsEnum ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |
| `` Value `` | `` uint8 `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:SetBlackboardValueAsEnum ``

## `` BTFunctionLibrary:SetBlackboardValueAsFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |
| `` Value `` | `` float `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:SetBlackboardValueAsFloat ``

## `` BTFunctionLibrary:SetBlackboardValueAsInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |
| `` Value `` | `` int32 `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:SetBlackboardValueAsInt ``

## `` BTFunctionLibrary:SetBlackboardValueAsName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |
| `` Value `` | `` FName `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:SetBlackboardValueAsName ``

## `` BTFunctionLibrary:SetBlackboardValueAsObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |
| `` Value `` | `` UObject* `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:SetBlackboardValueAsObject ``

## `` BTFunctionLibrary:SetBlackboardValueAsRotator ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |
| `` Value `` | `` FRotator `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:SetBlackboardValueAsRotator ``

## `` BTFunctionLibrary:SetBlackboardValueAsString ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |
| `` Value `` | `` FString `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:SetBlackboardValueAsString ``

## `` BTFunctionLibrary:SetBlackboardValueAsVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` Key `` | `` FBlackboardKeySelector `` | out, reference, const | — |
| `` Value `` | `` FVector `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:SetBlackboardValueAsVector ``

## `` BTFunctionLibrary:StartUsingExternalEvent ``

Инициализировать переменные, помеченные как "память для экземпляров", и задать актора-владельца для операций с информационной доской

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |
| `` OwningActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:StartUsingExternalEvent ``

## `` BTFunctionLibrary:StopUsingExternalEvent ``

Сохранить переменные, помеченные как "память для экземпляров", и вычистить актора-владельца

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeOwner `` | `` UBTNode* `` | — | — |

`` /Script/AIModule.BTFunctionLibrary:StopUsingExternalEvent ``

## `` BTService_BlueprintBase:IsServiceActive ``

проверить активность службы

Результат — `` bool ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.BTService_BlueprintBase:IsServiceActive ``

## `` BTService_BlueprintBase:ReceiveActivation ``

служба стала активной
    @Note Если реализуются типовая версия события и версия ИИ, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.BTService_BlueprintBase:ReceiveActivation ``

## `` BTService_BlueprintBase:ReceiveActivationAI ``

Альтернативная версия ИИ функции ReceiveActivation.
    @see Подробнее: ReceiveActivation
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.BTService_BlueprintBase:ReceiveActivationAI ``

## `` BTService_BlueprintBase:ReceiveDeactivation ``

служба стала неактивной
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.BTService_BlueprintBase:ReceiveDeactivation ``

## `` BTService_BlueprintBase:ReceiveDeactivationAI ``

Альтернативная версия ИИ функции ReceiveDeactivation.
    @see Подробнее: ReceiveDeactivation
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.BTService_BlueprintBase:ReceiveDeactivationAI ``

## `` BTService_BlueprintBase:ReceiveSearchStart ``

функция поиска задачи входит в ветвь дерева
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.BTService_BlueprintBase:ReceiveSearchStart ``

## `` BTService_BlueprintBase:ReceiveSearchStartAI ``

Альтернативная версия ИИ функции ReceiveSearchStart.
    @see Подробнее: ReceiveSearchStart
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.BTService_BlueprintBase:ReceiveSearchStartAI ``

## `` BTService_BlueprintBase:ReceiveTick ``

функция такта
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |
| `` DeltaSeconds `` | `` float `` | — | — |

`` /Script/AIModule.BTService_BlueprintBase:ReceiveTick ``

## `` BTService_BlueprintBase:ReceiveTickAI ``

Альтернативная версия ИИ функции ReceiveTick.
    @see Подробнее: ReceiveTick
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |
| `` DeltaSeconds `` | `` float `` | — | — |

`` /Script/AIModule.BTService_BlueprintBase:ReceiveTickAI ``

## `` BTTask_BlueprintBase:FinishAbort ``

прерывает выполнение задачи

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

`` /Script/AIModule.BTTask_BlueprintBase:FinishAbort ``

## `` BTTask_BlueprintBase:FinishExecute ``

завершает выполнение задачи с результатом Success или Fail

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSuccess `` | `` bool `` | — | — |

`` /Script/AIModule.BTTask_BlueprintBase:FinishExecute ``

## `` BTTask_BlueprintBase:IsTaskAborting ``

проверить, прерывается ли текущая задача

Результат — `` bool ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.BTTask_BlueprintBase:IsTaskAborting ``

## `` BTTask_BlueprintBase:IsTaskExecuting ``

проверить, выполняется ли текущая задача

Результат — `` bool ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.BTTask_BlueprintBase:IsTaskExecuting ``

## `` BTTask_BlueprintBase:ReceiveAbort ``

Если граф схемы содержит это событие, то задача будет оставаться активной до вызова FinishAbort
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.BTTask_BlueprintBase:ReceiveAbort ``

## `` BTTask_BlueprintBase:ReceiveAbortAI ``

Альтернативная версия ИИ параметра ReceiveAbort
    @see Подробнее см. в описании ReceiveAbort
    @Note Обратите внимание: если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.BTTask_BlueprintBase:ReceiveAbortAI ``

## `` BTTask_BlueprintBase:ReceiveExecute ``

Точка входа. Задача останется активной, пока не будет вызвана команда FinishExecute.
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.BTTask_BlueprintBase:ReceiveExecute ``

## `` BTTask_BlueprintBase:ReceiveExecuteAI ``

Альтернативная версия ИИ параметра ReceiveExecute
    @see Подробнее см. ReceiveExecute
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.BTTask_BlueprintBase:ReceiveExecuteAI ``

## `` BTTask_BlueprintBase:ReceiveTick ``

функция такта
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerActor `` | `` AActor* `` | — | — |
| `` DeltaSeconds `` | `` float `` | — | — |

`` /Script/AIModule.BTTask_BlueprintBase:ReceiveTick ``

## `` BTTask_BlueprintBase:ReceiveTickAI ``

Альтернативная версия ИИ функции такта.
    @see Подробнее: ReceiveTick
    @Note Если реализуются типовая версия и версия ИИ события, то вызывается только более подходящая,
    то есть версия ИИ, если событие вызывается для ИИ, иначе — типовая

Результат — `` void ``.

Категория — AI.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerController `` | `` AAIController* `` | — | — |
| `` ControlledPawn `` | `` APawn* `` | — | — |
| `` DeltaSeconds `` | `` float `` | — | — |

`` /Script/AIModule.BTTask_BlueprintBase:ReceiveTickAI ``

## `` BTTask_BlueprintBase:SetFinishOnMessage ``

Выполнение задачи будет завершено (с результатом "Успех") после получения определённого сообщения

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MessageName `` | `` FName `` | — | — |

`` /Script/AIModule.BTTask_BlueprintBase:SetFinishOnMessage ``

## `` BTTask_BlueprintBase:SetFinishOnMessageWithId ``

Выполнение задачи будет завершено (с результатом "Успех") после получения определённого сообщения с указанным идентификатором

Результат — `` void ``.

Категория — AI|BehaviorTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MessageName `` | `` FName `` | — | — |
| `` RequestID `` | `` int32 `` | — | `` -1 `` |

`` /Script/AIModule.BTTask_BlueprintBase:SetFinishOnMessageWithId ``

## `` BehaviorTreeComponent:AddCooldownTagDuration ``

добавить к длительности тега восстановления

Результат — `` void ``.

Категория — AI|Logic.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CooldownTag `` | `` FGameplayTag `` | — | — |
| `` CooldownDuration `` | `` float `` | — | — |
| `` bAddToExistingDuration `` | `` bool `` | — | — |

`` /Script/AIModule.BehaviorTreeComponent:AddCooldownTagDuration ``

## `` BehaviorTreeComponent:GetTagCooldownEndTime ``

@return время окончания тега восстановления. 0.0f, если не найден CooldownTag

Результат — `` double ``.

Категория — AI|Logic.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CooldownTag `` | `` FGameplayTag `` | — | — |

`` /Script/AIModule.BehaviorTreeComponent:GetTagCooldownEndTime ``

## `` BehaviorTreeComponent:SetDynamicSubtree ``

назначить поддерево задаче RunBehaviorDynamic, указанной тегом.

Результат — `` void ``.

Категория — AI|Logic.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InjectTag `` | `` FGameplayTag `` | — | — |
| `` BehaviorAsset `` | `` UBehaviorTree* `` | — | — |

`` /Script/AIModule.BehaviorTreeComponent:SetDynamicSubtree ``

## `` BlackboardAssetProvider:GetBlackboardAsset ``

Возвращает значение BlackboardData, на которое ссылается объект-владелец.

Результат — `` UBlackboardData* ``.

Категория — GameplayTags.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.BlackboardAssetProvider:GetBlackboardAsset ``

## `` BlackboardComponent:ClearValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:ClearValue ``

## `` BlackboardComponent:GetLocationFromEntry ``

вернуть false, если не удалось выполнить вызов (вероятно, такой записи нет в информационной доске)

Результат — `` bool ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` ResultLocation `` | `` FVector `` | out | — |

`` /Script/AIModule.BlackboardComponent:GetLocationFromEntry ``

## `` BlackboardComponent:GetRotationFromEntry ``

вернуть false, если не удалось выполнить вызов (вероятно, такой записи нет в информационной доске)

Результат — `` bool ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` ResultRotation `` | `` FRotator `` | out | — |

`` /Script/AIModule.BlackboardComponent:GetRotationFromEntry ``

## `` BlackboardComponent:GetValueAsBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:GetValueAsBool ``

## `` BlackboardComponent:GetValueAsClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UClass* ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:GetValueAsClass ``

## `` BlackboardComponent:GetValueAsEnum ``

В метаданных движка назначение этой функции не описано.

Результат — `` uint8 ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:GetValueAsEnum ``

## `` BlackboardComponent:GetValueAsFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:GetValueAsFloat ``

## `` BlackboardComponent:GetValueAsInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:GetValueAsInt ``

## `` BlackboardComponent:GetValueAsName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:GetValueAsName ``

## `` BlackboardComponent:GetValueAsObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:GetValueAsObject ``

## `` BlackboardComponent:GetValueAsRotator ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRotator ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:GetValueAsRotator ``

## `` BlackboardComponent:GetValueAsString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:GetValueAsString ``

## `` BlackboardComponent:GetValueAsVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:GetValueAsVector ``

## `` BlackboardComponent:IsVectorValueSet ``

Если значение вектора установлено (и не сброшено), эта функция возвращает значение true (указывая, что значение действительно).  Если оно не установлено, то значение вектора недействительно и данная функция возвратит значение false.  (Также возвращает значение false, если указанный ключ не содержит вектор.)

Результат — `` bool ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |

`` /Script/AIModule.BlackboardComponent:IsVectorValueSet ``

## `` BlackboardComponent:SetValueAsBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` BoolValue `` | `` bool `` | — | — |

`` /Script/AIModule.BlackboardComponent:SetValueAsBool ``

## `` BlackboardComponent:SetValueAsClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` ClassValue `` | `` UClass* `` | — | — |

`` /Script/AIModule.BlackboardComponent:SetValueAsClass ``

## `` BlackboardComponent:SetValueAsEnum ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` EnumValue `` | `` uint8 `` | — | — |

`` /Script/AIModule.BlackboardComponent:SetValueAsEnum ``

## `` BlackboardComponent:SetValueAsFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` FloatValue `` | `` float `` | — | — |

`` /Script/AIModule.BlackboardComponent:SetValueAsFloat ``

## `` BlackboardComponent:SetValueAsInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` IntValue `` | `` int32 `` | — | — |

`` /Script/AIModule.BlackboardComponent:SetValueAsInt ``

## `` BlackboardComponent:SetValueAsName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` NameValue `` | `` FName `` | — | — |

`` /Script/AIModule.BlackboardComponent:SetValueAsName ``

## `` BlackboardComponent:SetValueAsObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` ObjectValue `` | `` UObject* `` | — | — |

`` /Script/AIModule.BlackboardComponent:SetValueAsObject ``

## `` BlackboardComponent:SetValueAsRotator ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` VectorValue `` | `` FRotator `` | — | — |

`` /Script/AIModule.BlackboardComponent:SetValueAsRotator ``

## `` BlackboardComponent:SetValueAsString ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` StringValue `` | `` FString `` | — | — |

`` /Script/AIModule.BlackboardComponent:SetValueAsString ``

## `` BlackboardComponent:SetValueAsVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Components|Blackboard.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyName `` | `` FName `` | out, reference, const | — |
| `` VectorValue `` | `` FVector `` | — | — |

`` /Script/AIModule.BlackboardComponent:SetValueAsVector ``

## `` BrainComponent:IsPaused ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Logic.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.BrainComponent:IsPaused ``

## `` BrainComponent:IsRunning ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Logic.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.BrainComponent:IsRunning ``

## `` BrainComponent:RestartLogic ``

Перезапускает текущую или ранее запущенную логику мозга.

Результат — `` void ``.

Категория — AI|Logic.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AIModule.BrainComponent:RestartLogic ``

## `` BrainComponent:StartLogic ``

Запускает логику мозга. Если мозг уже запущен, больше выполняться ничего не будет.

Результат — `` void ``.

Категория — AI|Logic.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AIModule.BrainComponent:StartLogic ``

## `` BrainComponent:StopLogic ``

Останавливает текущую логику мозга.

Результат — `` void ``.

Категория — AI|Logic.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Reason `` | `` FString `` | — | — |

`` /Script/AIModule.BrainComponent:StopLogic ``

## `` CrowdFollowingComponent:SuspendCrowdSteering ``

основной переключатель управления толпой и избегания столкновений

Результат — `` void ``.

Категория — Crowd.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSuspend `` | `` bool `` | — | — |

`` /Script/AIModule.CrowdFollowingComponent:SuspendCrowdSteering ``

## `` EnvQueryContext_BlueprintBase:ProvideActorsSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` QuerierObject `` | `` UObject* `` | — | — |
| `` QuerierActor `` | `` AActor* `` | — | — |
| `` ResultingActorsSet `` | `` TArray<AActor*> `` | out | — |

`` /Script/AIModule.EnvQueryContext_BlueprintBase:ProvideActorsSet ``

## `` EnvQueryContext_BlueprintBase:ProvideLocationsSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` QuerierObject `` | `` UObject* `` | — | — |
| `` QuerierActor `` | `` AActor* `` | — | — |
| `` ResultingLocationSet `` | `` TArray<FVector> `` | out | — |

`` /Script/AIModule.EnvQueryContext_BlueprintBase:ProvideLocationsSet ``

## `` EnvQueryContext_BlueprintBase:ProvideSingleActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` QuerierObject `` | `` UObject* `` | — | — |
| `` QuerierActor `` | `` AActor* `` | — | — |
| `` ResultingActor `` | `` AActor* `` | out | — |

`` /Script/AIModule.EnvQueryContext_BlueprintBase:ProvideSingleActor ``

## `` EnvQueryContext_BlueprintBase:ProvideSingleLocation ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Event, Public, HasOutParms, HasDefaults, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` QuerierObject `` | `` UObject* `` | — | — |
| `` QuerierActor `` | `` AActor* `` | — | — |
| `` ResultingLocation `` | `` FVector `` | out | — |

`` /Script/AIModule.EnvQueryContext_BlueprintBase:ProvideSingleLocation ``

## `` EnvQueryGenerator_BlueprintBase:AddGeneratedActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — EQS.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GeneratedActor `` | `` AActor* `` | — | — |

`` /Script/AIModule.EnvQueryGenerator_BlueprintBase:AddGeneratedActor ``

## `` EnvQueryGenerator_BlueprintBase:AddGeneratedVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — EQS.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GeneratedVector `` | `` FVector `` | — | — |

`` /Script/AIModule.EnvQueryGenerator_BlueprintBase:AddGeneratedVector ``

## `` EnvQueryGenerator_BlueprintBase:DoItemGeneration ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Generator.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextLocations `` | `` TArray<FVector> `` | out, reference, const | — |

`` /Script/AIModule.EnvQueryGenerator_BlueprintBase:DoItemGeneration ``

## `` EnvQueryGenerator_BlueprintBase:DoItemGenerationFromActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Generator.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextActors `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/AIModule.EnvQueryGenerator_BlueprintBase:DoItemGenerationFromActors ``

## `` EnvQueryGenerator_BlueprintBase:GetQuerier ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — EQS.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.EnvQueryGenerator_BlueprintBase:GetQuerier ``

## `` EnvQueryInstanceBlueprintWrapper:EQSQueryDoneSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` QueryInstance `` | `` UEnvQueryInstanceBlueprintWrapper* `` | — | — |
| `` QueryStatus `` | `` TEnumAsByte<EEnvQueryStatus::Type> `` | — | — |

`` /Script/AIModule.EnvQueryInstanceBlueprintWrapper:EQSQueryDoneSignature__DelegateSignature ``

## `` EnvQueryInstanceBlueprintWrapper:GetItemScore ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — AI|EQS.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ItemIndex `` | `` int32 `` | — | — |

`` /Script/AIModule.EnvQueryInstanceBlueprintWrapper:GetItemScore ``

## `` EnvQueryInstanceBlueprintWrapper:GetQueryResultsAsActors ``

Выводит массив, заполненный итоговыми акторами.  Следует учесть, что это имеет смысл только если ItemType является производным типом от EnvQueryItemType_ActorBase.  Если действительных результатов нет, возвращает значение false.

Результат — `` bool ``.

Категория — AI|EQS.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ResultActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/AIModule.EnvQueryInstanceBlueprintWrapper:GetQueryResultsAsActors ``

## `` EnvQueryInstanceBlueprintWrapper:GetQueryResultsAsLocations ``

Выводит массив местоположений элементов, сгенерированных по запросу. Если по запросу сгенерированы акторы, массив будет содержать их местоположения.  Если действительных результатов нет, возвращает false.

Результат — `` bool ``.

Категория — AI|EQS.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ResultLocations `` | `` TArray<FVector> `` | out | — |

`` /Script/AIModule.EnvQueryInstanceBlueprintWrapper:GetQueryResultsAsLocations ``

## `` EnvQueryInstanceBlueprintWrapper:GetResultsAsActors ``

НЕ ПОДДЕРЖИВАЕТСЯ!  Использовать вместо этого GetQueryResultsAsActors.  Возвращает массив, заполненный итоговыми акторами. Следует учесть, что это имеет смысл только если ItemType является производным типом от EnvQueryItemType_ActorBase.

Результат — `` TArray<AActor*> ``.

Категория — AI|EQS.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.EnvQueryInstanceBlueprintWrapper:GetResultsAsActors ``

## `` EnvQueryInstanceBlueprintWrapper:GetResultsAsLocations ``

НЕ ПОДДЕРЖИВАЕТСЯ! Используйте GetQueryResultsAsLocations.  Возвращает массив местоположений, сгенерированных по запросу. Если по запросу сгенерированы акторы, массив будет содержать их местоположения.

Результат — `` TArray<FVector> ``.

Категория — AI|EQS.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.EnvQueryInstanceBlueprintWrapper:GetResultsAsLocations ``

## `` EnvQueryInstanceBlueprintWrapper:SetNamedParam ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|EQS.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FName `` | — | — |
| `` Value `` | `` float `` | — | — |

`` /Script/AIModule.EnvQueryInstanceBlueprintWrapper:SetNamedParam ``

## `` EnvQueryManager:RunEQSQuery ``

В метаданных движка назначение этой функции не описано.

Результат — `` UEnvQueryInstanceBlueprintWrapper* ``.

Категория — AI|EQS.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` QueryTemplate `` | `` UEnvQuery* `` | — | — |
| `` Querier `` | `` UObject* `` | — | — |
| `` RunMode `` | `` TEnumAsByte<EEnvQueryRunMode::Type> `` | — | — |
| `` WrapperClass `` | `` TSubclassOf<UEnvQueryInstanceBlueprintWrapper> `` | — | — |

`` /Script/AIModule.EnvQueryManager:RunEQSQuery ``

## `` GeneratedNavLinksProxy:ReceiveSmartLinkReached ``

Вызывается, когда агент достигает смарт-ссылки при движении по пути.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, HasDefaults, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Agent `` | `` AActor* `` | — | — |
| `` Destination `` | `` FVector `` | const | — |

`` /Script/AIModule.GeneratedNavLinksProxy:ReceiveSmartLinkReached ``

## `` LinkReachedSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MovingActor `` | `` AActor* `` | — | — |
| `` DestinationPoint `` | `` FVector `` | const | — |

`` /Script/AIModule.LinkReachedSignature__DelegateSignature ``

## `` MoveTaskCompletedSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Result `` | `` TEnumAsByte<EPathFollowingResult::Type> `` | — | — |
| `` AIController `` | `` AAIController* `` | — | — |

`` /Script/AIModule.MoveTaskCompletedSignature__DelegateSignature ``

## `` NavLinkProxy:CopyEndPointsFromSimpleLinkToSmartLink ``

Копирует конечные точки NavLink из первой записи массива PointLinks. Это
 вспомогательная функция, формирующая смарт-ссылки для рисования
 виджетов FVector в редакторе.

Результат — `` void ``.

Категория — SmartLink.

Флаги — Final, RequiredAPI, Native, Public, EditorOnly.

`` /Script/AIModule.NavLinkProxy:CopyEndPointsFromSimpleLinkToSmartLink ``

## `` NavLinkProxy:HasMovingAgents ``

проверить, не переходит ли в данный момент какой-либо агент по смарт-ссылке

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.NavLinkProxy:HasMovingAgents ``

## `` NavLinkProxy:IsSmartLinkEnabled ``

проверить, включена ли смарт-ссылка

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.NavLinkProxy:IsSmartLinkEnabled ``

## `` NavLinkProxy:ReceiveSmartLinkReached ``

вызывается, если агент находит смарт-ссылку через путь, для возврата контроля использовать ResumePathFollowing()

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, HasOutParms, HasDefaults, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Agent `` | `` AActor* `` | — | — |
| `` Destination `` | `` FVector `` | out, reference, const | — |

`` /Script/AIModule.NavLinkProxy:ReceiveSmartLinkReached ``

## `` NavLinkProxy:ResumePathFollowing ``

возобновить нормальное следование пути

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Agent `` | `` AActor* `` | — | — |

`` /Script/AIModule.NavLinkProxy:ResumePathFollowing ``

## `` NavLinkProxy:SetSmartLinkEnabled ``

изменить состояние смарт-ссылки

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | — | — |

`` /Script/AIModule.NavLinkProxy:SetSmartLinkEnabled ``

## `` NavLocalGridManager:AddLocalNavigationGridForBox ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Location `` | `` FVector `` | out, reference, const | — |
| `` Extent `` | `` FVector `` | — | `` 1.000000,1.000000,1.000000 `` |
| `` Rotation `` | `` FRotator `` | — | — |
| `` Radius2D `` | `` int32 `` | const | `` 5 `` |
| `` Height `` | `` float `` | const | `` 100.000000 `` |
| `` bRebuildGrids `` | `` bool `` | — | `` true `` |

`` /Script/AIModule.NavLocalGridManager:AddLocalNavigationGridForBox ``

## `` NavLocalGridManager:AddLocalNavigationGridForCapsule ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Location `` | `` FVector `` | out, reference, const | — |
| `` CapsuleRadius `` | `` float `` | — | — |
| `` CapsuleHalfHeight `` | `` float `` | — | — |
| `` Radius2D `` | `` int32 `` | const | `` 5 `` |
| `` Height `` | `` float `` | const | `` 100.000000 `` |
| `` bRebuildGrids `` | `` bool `` | — | `` true `` |

`` /Script/AIModule.NavLocalGridManager:AddLocalNavigationGridForCapsule ``

## `` NavLocalGridManager:AddLocalNavigationGridForPoint ``

создаёт данные новой сетки для одиночной точки

Результат — `` int32 ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Location `` | `` FVector `` | out, reference, const | — |
| `` Radius2D `` | `` int32 `` | const | `` 5 `` |
| `` Height `` | `` float `` | const | `` 100.000000 `` |
| `` bRebuildGrids `` | `` bool `` | — | `` true `` |

`` /Script/AIModule.NavLocalGridManager:AddLocalNavigationGridForPoint ``

## `` NavLocalGridManager:AddLocalNavigationGridForPoints ``

создаёт единую решётку данных для набора точек

Результат — `` int32 ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Locations `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Radius2D `` | `` int32 `` | const | `` 5 `` |
| `` Height `` | `` float `` | const | `` 100.000000 `` |
| `` bRebuildGrids `` | `` bool `` | — | `` true `` |

`` /Script/AIModule.NavLocalGridManager:AddLocalNavigationGridForPoints ``

## `` NavLocalGridManager:FindLocalNavigationGridPath ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Start `` | `` FVector `` | out, reference, const | — |
| `` End `` | `` FVector `` | out, reference, const | — |
| `` PathPoints `` | `` TArray<FVector> `` | out | — |

`` /Script/AIModule.NavLocalGridManager:FindLocalNavigationGridPath ``

## `` NavLocalGridManager:RemoveLocalNavigationGrid ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` GridId `` | `` int32 `` | — | — |
| `` bRebuildGrids `` | `` bool `` | — | `` true `` |

`` /Script/AIModule.NavLocalGridManager:RemoveLocalNavigationGrid ``

## `` NavLocalGridManager:SetLocalNavigationGridDensity ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AI|Navigation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` CellSize `` | `` float `` | — | — |

`` /Script/AIModule.NavLocalGridManager:SetLocalNavigationGridDensity ``

## `` OAISimpleDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MovementResult `` | `` TEnumAsByte<EPathFollowingResult::Type> `` | — | — |

`` /Script/AIModule.OAISimpleDelegate__DelegateSignature ``

## `` PathFollowingComponent:GetPathActionType ``

В метаданных движка назначение этой функции не описано.

Результат — `` TEnumAsByte<EPathFollowingAction::Type> ``.

Категория — AI|Components|PathFollowing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.PathFollowingComponent:GetPathActionType ``

## `` PathFollowingComponent:GetPathDestination ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — AI|Components|PathFollowing.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.PathFollowingComponent:GetPathDestination ``

## `` PathFollowingComponent:OnActorBump ``

вызывается при столкновении агента перемещения с другим актором

Результат — `` void ``.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SelfActor `` | `` AActor* `` | — | — |
| `` OtherActor `` | `` AActor* `` | — | — |
| `` NormalImpulse `` | `` FVector `` | — | — |
| `` Hit `` | `` FHitResult `` | out, reference, const | — |

`` /Script/AIModule.PathFollowingComponent:OnActorBump ``

## `` PathFollowingComponent:OnNavDataRegistered ``

вызывается при регистрации NavigationSystem нового типа данных навигации, когда этого экземпляр
    компонента имеет пустое значение MyNavData. Обычно это применяется в случаях, когда агенты ИИ размещаются на уровнях
    вручную.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NavData `` | `` ANavigationData* `` | — | — |

`` /Script/AIModule.PathFollowingComponent:OnNavDataRegistered ``

## `` PawnSensingComponent:GetPeripheralVisionAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — AI|Components|PawnSensing.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.PawnSensingComponent:GetPeripheralVisionAngle ``

## `` PawnSensingComponent:GetPeripheralVisionCosine ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — AI|Components|PawnSensing.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AIModule.PawnSensingComponent:GetPeripheralVisionCosine ``

## `` PawnSensingComponent:HearNoiseDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instigator `` | `` APawn* `` | — | — |
| `` Location `` | `` FVector `` | out, reference, const | — |
| `` Volume `` | `` float `` | — | — |

`` /Script/AIModule.PawnSensingComponent:HearNoiseDelegate__DelegateSignature ``

## `` PawnSensingComponent:SeePawnDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pawn `` | `` APawn* `` | — | — |

`` /Script/AIModule.PawnSensingComponent:SeePawnDelegate__DelegateSignature ``

## `` PawnSensingComponent:SetPeripheralVisionAngle ``

Устанавливает PeripheralVisionAngle. Вычисляет PeripheralVisionCosine по PeripheralVisionAngle

Результат — `` void ``.

Категория — AI|Components|PawnSensing.

Флаги — RequiredAPI, BlueprintAuthorityOnly, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewPeripheralVisionAngle `` | `` float `` | const | — |

`` /Script/AIModule.PawnSensingComponent:SetPeripheralVisionAngle ``

## `` PawnSensingComponent:SetSensingInterval ``

Меняет значение SensingInterval.
Если мы в настоящий момент ожидаем значения интервала, этот параметр может увеличить или уменьшить его.
Значение <= 0 блокирует любые обновления.

Результат — `` void ``.

Категория — AI|Components|PawnSensing.

Флаги — RequiredAPI, BlueprintAuthorityOnly, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewSensingInterval `` | `` float `` | const | — |

`` /Script/AIModule.PawnSensingComponent:SetSensingInterval ``

## `` PawnSensingComponent:SetSensingUpdatesEnabled ``

Включает и отключает обновление восприятия. Таймер сбрасывается в любом случае.

Результат — `` void ``.

Категория — AI|Components|PawnSensing.

Флаги — RequiredAPI, BlueprintAuthorityOnly, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | const | — |

`` /Script/AIModule.PawnSensingComponent:SetSensingUpdatesEnabled ``

## `` PerceptionUpdatedDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdatedActors `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/AIModule.PerceptionUpdatedDelegate__DelegateSignature ``

## `` SmartLinkReachedSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MovingActor `` | `` AActor* `` | — | — |
| `` DestinationPoint `` | `` FVector `` | out, reference, const | — |

`` /Script/AIModule.SmartLinkReachedSignature__DelegateSignature ``

## `` ValueOrBBKeyBlueprintUtility:GetBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_Bool `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetBool ``

## `` ValueOrBBKeyBlueprintUtility:GetClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UClass* ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_Class `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetClass ``

## `` ValueOrBBKeyBlueprintUtility:GetEnum ``

В метаданных движка назначение этой функции не описано.

Результат — `` uint8 ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_Enum `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetEnum ``

## `` ValueOrBBKeyBlueprintUtility:GetFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_Float `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetFloat ``

## `` ValueOrBBKeyBlueprintUtility:GetInt32 ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_Int32 `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetInt32 ``

## `` ValueOrBBKeyBlueprintUtility:GetName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_Name `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetName ``

## `` ValueOrBBKeyBlueprintUtility:GetObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_Object `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetObject ``

## `` ValueOrBBKeyBlueprintUtility:GetRotator ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRotator ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_Rotator `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetRotator ``

## `` ValueOrBBKeyBlueprintUtility:GetString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_String `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetString ``

## `` ValueOrBBKeyBlueprintUtility:GetStruct ``

В метаданных движка назначение этой функции не описано.

Результат — `` FInstancedStruct ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_Struct `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetStruct ``

## `` ValueOrBBKeyBlueprintUtility:GetVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — Blackboard.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FValueOrBBKey_Vector `` | out, reference, const | — |
| `` BehaviorTreeComp `` | `` UBehaviorTreeComponent* `` | const | — |

`` /Script/AIModule.ValueOrBBKeyBlueprintUtility:GetVector ``

