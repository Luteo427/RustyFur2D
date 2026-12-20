# OnlineSubsystemUtils

[Все модули](README.md)

## `` AchievementBlueprintLibrary:GetCachedAchievementDescription ``

выход

Результат — `` void ``.

Категория — Online|Achievements.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` AchievementID `` | `` FName `` | — | — |
| `` bFoundID `` | `` bool `` | out | — |
| `` Title `` | `` FText `` | out | — |
| `` LockedDescription `` | `` FText `` | out | — |
| `` UnlockedDescription `` | `` FText `` | out | — |
| `` bHidden `` | `` bool `` | out | — |

`` /Script/OnlineSubsystemUtils.AchievementBlueprintLibrary:GetCachedAchievementDescription ``

## `` AchievementBlueprintLibrary:GetCachedAchievementProgress ``

выход

Результат — `` void ``.

Категория — Online|Achievements.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` AchievementID `` | `` FName `` | — | — |
| `` bFoundID `` | `` bool `` | out | — |
| `` Progress `` | `` float `` | out | — |

`` /Script/OnlineSubsystemUtils.AchievementBlueprintLibrary:GetCachedAchievementProgress ``

## `` AchievementQueryCallbackProxy:CacheAchievementDescriptions ``

Получает и кэширует описания достижений из Online Subsystem по умолчанию

Результат — `` UAchievementQueryCallbackProxy* ``.

Категория — Online|Achievements.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.AchievementQueryCallbackProxy:CacheAchievementDescriptions ``

## `` AchievementQueryCallbackProxy:CacheAchievements ``

Получает и кэширует прогресс достижений из Online Subsystem по умолчанию

Результат — `` UAchievementQueryCallbackProxy* ``.

Категория — Online|Achievements.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.AchievementQueryCallbackProxy:CacheAchievements ``

## `` AchievementWriteCallbackProxy:WriteProgress ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAchievementWriteCallbackProxy* ``.

Категория — Online|Achievements.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` AchievementName `` | `` FString `` | — | — |
| `` Progress `` | `` float `` | — | `` 100.000000 `` |
| `` UserTag `` | `` int32 `` | — | `` 0 `` |

`` /Script/OnlineSubsystemUtils.AchievementWriteCallbackProxy:WriteProgress ``

## `` AchievementWriteCompleteDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WrittenAchievementName `` | `` FString `` | — | — |
| `` WrittenProgress `` | `` float `` | — | — |
| `` WrittenUserTag `` | `` int32 `` | — | — |

`` /Script/OnlineSubsystemUtils.AchievementWriteCompleteDelegate__DelegateSignature ``

## `` AchievementWriteDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WrittenAchievementName `` | `` FName `` | — | — |
| `` WrittenProgress `` | `` float `` | — | — |
| `` WrittenUserTag `` | `` int32 `` | — | — |

`` /Script/OnlineSubsystemUtils.AchievementWriteDelegate__DelegateSignature ``

## `` BlueprintFindSessionsResultDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Results `` | `` TArray<FBlueprintSessionResult> `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.BlueprintFindSessionsResultDelegate__DelegateSignature ``

## `` ConnectionCallbackProxy:ConnectToService ``

Подключение к онлайн-сервису, например Google Play

Результат — `` UConnectionCallbackProxy* ``.

Категория — Online|Achievements.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.ConnectionCallbackProxy:ConnectToService ``

## `` CreateSessionCallbackProxy:CreateSession ``

Создаёт сеанс с сетевыми сервисами по умолчанию

Результат — `` UCreateSessionCallbackProxy* ``.

Категория — Online|Session.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` PublicConnections `` | `` int32 `` | — | — |
| `` bUseLAN `` | `` bool `` | — | — |
| `` bUseLobbiesIfAvailable `` | `` bool `` | — | `` true `` |

`` /Script/OnlineSubsystemUtils.CreateSessionCallbackProxy:CreateSession ``

## `` DestroySessionCallbackProxy:DestroySession ``

Уничтожает сеанс, ранее созданный Online Subsystem по умолчанию

Результат — `` UDestroySessionCallbackProxy* ``.

Категория — Online|Session.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.DestroySessionCallbackProxy:DestroySession ``

## `` EndMatchCallbackProxy:EndMatch ``

Завершить текущий матч, пока идёт ход текущего игрока

Результат — `` UEndMatchCallbackProxy* ``.

Категория — Online|TurnBased.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` MatchActor `` | `` TScriptInterface<ITurnBasedMatchInterface> `` | — | — |
| `` MatchID `` | `` FString `` | — | — |
| `` LocalPlayerOutcome `` | `` TEnumAsByte<EMPMatchOutcome::Outcome> `` | — | — |
| `` OtherPlayersOutcome `` | `` TEnumAsByte<EMPMatchOutcome::Outcome> `` | — | — |

`` /Script/OnlineSubsystemUtils.EndMatchCallbackProxy:EndMatch ``

## `` EndTurnCallbackProxy:EndTurn ``

Заканчивает поворот текущего игрока

Результат — `` UEndTurnCallbackProxy* ``.

Категория — Online|TurnBased.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` MatchID `` | `` FString `` | — | — |
| `` TurnBasedMatchInterface `` | `` TScriptInterface<ITurnBasedMatchInterface> `` | — | — |

`` /Script/OnlineSubsystemUtils.EndTurnCallbackProxy:EndTurn ``

## `` FindSessionsCallbackProxy:FindSessions ``

Выполняет поиск анонсированных сеансов с сетевыми сервисами по умолчанию

Результат — `` UFindSessionsCallbackProxy* ``.

Категория — Online|Session.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` MaxResults `` | `` int32 `` | — | — |
| `` bUseLAN `` | `` bool `` | — | — |
| `` bUseLobbies `` | `` bool `` | — | — |

`` /Script/OnlineSubsystemUtils.FindSessionsCallbackProxy:FindSessions ``

## `` FindSessionsCallbackProxy:GetCurrentPlayers ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Online|Session.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Result `` | `` FBlueprintSessionResult `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.FindSessionsCallbackProxy:GetCurrentPlayers ``

## `` FindSessionsCallbackProxy:GetMaxPlayers ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Online|Session.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Result `` | `` FBlueprintSessionResult `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.FindSessionsCallbackProxy:GetMaxPlayers ``

## `` FindSessionsCallbackProxy:GetPingInMs ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Online|Session.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Result `` | `` FBlueprintSessionResult `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.FindSessionsCallbackProxy:GetPingInMs ``

## `` FindSessionsCallbackProxy:GetServerName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — Online|Session.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Result `` | `` FBlueprintSessionResult `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.FindSessionsCallbackProxy:GetServerName ``

## `` FindTurnBasedMatchCallbackProxy:FindTurnBasedMatch ``

Для поиска совпадений использовать реализованную на платформе службу подбора (игровой центр и т. п.).

Результат — `` UFindTurnBasedMatchCallbackProxy* ``.

Категория — Online|TurnBased.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` MatchActor `` | `` TScriptInterface<ITurnBasedMatchInterface> `` | — | — |
| `` MinPlayers `` | `` int32 `` | — | — |
| `` MaxPlayers `` | `` int32 `` | — | — |
| `` PlayerGroup `` | `` int32 `` | — | — |
| `` ShowExistingMatches `` | `` bool `` | — | — |

`` /Script/OnlineSubsystemUtils.FindTurnBasedMatchCallbackProxy:FindTurnBasedMatch ``

## `` InAppPurchaseCallbackProxy2:CreateProxyObjectForInAppPurchase ``

Запускает транзакцию по указанному идентификатору продукта

Результат — `` UInAppPurchaseCallbackProxy2* ``.

Категория — Online|InAppPurchase.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` ProductRequest `` | `` FInAppPurchaseProductRequest2 `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseCallbackProxy2:CreateProxyObjectForInAppPurchase ``

## `` InAppPurchaseCallbackProxy2:CreateProxyObjectForInAppPurchaseQueryOwned ``

В метаданных движка назначение этой функции не описано.

Результат — `` UInAppPurchaseCallbackProxy2* ``.

Категория — Online|InAppPurchase.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseCallbackProxy2:CreateProxyObjectForInAppPurchaseQueryOwned ``

## `` InAppPurchaseCallbackProxy2:CreateProxyObjectForInAppPurchaseUnprocessedPurchases ``

В метаданных движка назначение этой функции не описано.

Результат — `` UInAppPurchaseCallbackProxy2* ``.

Категория — Online|InAppPurchase.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseCallbackProxy2:CreateProxyObjectForInAppPurchaseUnprocessedPurchases ``

## `` InAppPurchaseCheckoutCallbackProxy:CreateProxyObjectForInAppPurchaseCheckout ``

Запускает транзакцию по указанному идентификатору продукта

Результат — `` UInAppPurchaseCheckoutCallbackProxy* ``.

Категория — Online|InAppPurchase.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` ProductRequest `` | `` FInAppPurchaseProductRequest2 `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseCheckoutCallbackProxy:CreateProxyObjectForInAppPurchaseCheckout ``

## `` InAppPurchaseFinalizeProxy:CreateProxyObjectForInAppPurchaseFinalize ``

Завершает транзакцию по предоставленному идентификатору транзакции

Результат — `` UInAppPurchaseFinalizeProxy* ``.

Категория — Online|InAppPurchase.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAppPurchaseReceipt `` | `` FInAppPurchaseReceiptInfo2 `` | out, reference, const | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseFinalizeProxy:CreateProxyObjectForInAppPurchaseFinalize ``

## `` InAppPurchaseQuery2Result__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAppOfferInformation `` | `` TArray<FOnlineProxyStoreOffer> `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseQuery2Result__DelegateSignature ``

## `` InAppPurchaseQueryCallbackProxy2:CreateProxyObjectForInAppPurchaseQuery ``

Запрашивает целочисленное значение у InAppPurchase

Результат — `` UInAppPurchaseQueryCallbackProxy2* ``.

Категория — Online|InAppPurchase.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` ProductIdentifiers `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseQueryCallbackProxy2:CreateProxyObjectForInAppPurchaseQuery ``

## `` InAppPurchaseReceiptsCallbackProxy:CreateProxyObjectForInAppPurchaseGetKnownReceipts ``

В метаданных движка назначение этой функции не описано.

Результат — `` UInAppPurchaseReceiptsCallbackProxy* ``.

Категория — Online|InAppPurchase.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseReceiptsCallbackProxy:CreateProxyObjectForInAppPurchaseGetKnownReceipts ``

## `` InAppPurchaseReceiptsCallbackProxy:CreateProxyObjectForInAppPurchaseQueryOwnedProducts ``

В метаданных движка назначение этой функции не описано.

Результат — `` UInAppPurchaseReceiptsCallbackProxy* ``.

Категория — Online|InAppPurchase.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseReceiptsCallbackProxy:CreateProxyObjectForInAppPurchaseQueryOwnedProducts ``

## `` InAppPurchaseReceiptsCallbackProxy:CreateProxyObjectForInAppPurchaseRestoreOwnedProducts ``

В метаданных движка назначение этой функции не описано.

Результат — `` UInAppPurchaseReceiptsCallbackProxy* ``.

Категория — Online|InAppPurchase.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseReceiptsCallbackProxy:CreateProxyObjectForInAppPurchaseRestoreOwnedProducts ``

## `` InAppPurchaseRestoreCallbackProxy2:CreateProxyObjectForInAppPurchaseRestore ``

Запускает транзакцию по указанному идентификатору продукта

Результат — `` UInAppPurchaseRestoreCallbackProxy2* ``.

Категория — Online|InAppPurchase.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ConsumableProductFlags `` | `` TArray<FInAppPurchaseProductRequest2> `` | out, reference, const | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseRestoreCallbackProxy2:CreateProxyObjectForInAppPurchaseRestore ``

## `` InAppPurchaseRestoreResult2__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PurchaseStatus `` | `` EInAppPurchaseStatus `` | — | — |
| `` InAppPurchaseRestoreInfo `` | `` TArray<FInAppPurchaseRestoreInfo2> `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseRestoreResult2__DelegateSignature ``

## `` InAppPurchaseResult2__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PurchaseStatus `` | `` EInAppPurchaseStatus `` | — | — |
| `` InAppPurchaseReceipts `` | `` TArray<FInAppPurchaseReceiptInfo2> `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.InAppPurchaseResult2__DelegateSignature ``

## `` JoinSessionCallbackProxy:JoinSession ``

Присоединяется к удалённому сеансу с сетевыми сервисами по умолчанию

Результат — `` UJoinSessionCallbackProxy* ``.

Категория — Online|Session.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` SearchResult `` | `` FBlueprintSessionResult `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.JoinSessionCallbackProxy:JoinSession ``

## `` LeaderboardBlueprintLibrary:WriteLeaderboardInteger ``

Записывает целочисленное значение в указанную таблицу лидеров

Результат — `` bool ``.

Категория — Online|Leaderboard.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` StatName `` | `` FName `` | — | — |
| `` StatValue `` | `` int32 `` | — | — |

`` /Script/OnlineSubsystemUtils.LeaderboardBlueprintLibrary:WriteLeaderboardInteger ``

## `` LeaderboardFlushCallbackProxy:CreateProxyObjectForFlush ``

Вызывается для внутреннего выполнения запроса

Результат — `` ULeaderboardFlushCallbackProxy* ``.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` SessionName `` | `` FName `` | — | — |

`` /Script/OnlineSubsystemUtils.LeaderboardFlushCallbackProxy:CreateProxyObjectForFlush ``

## `` LeaderboardQueryCallbackProxy:CreateProxyObjectForIntQuery ``

Запрашивает таблицу лидеров для целочисленного значения

Результат — `` ULeaderboardQueryCallbackProxy* ``.

Категория — Online|Leaderboard.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` StatName `` | `` FString `` | — | — |

`` /Script/OnlineSubsystemUtils.LeaderboardQueryCallbackProxy:CreateProxyObjectForIntQuery ``

## `` LeaderboardQueryResult__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LeaderboardValue `` | `` int32 `` | — | — |

`` /Script/OnlineSubsystemUtils.LeaderboardQueryResult__DelegateSignature ``

## `` LogoutCallbackProxy:Logout ``

Выполняет выход из онлайн-сервиса

Результат — `` ULogoutCallbackProxy* ``.

Категория — Online.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.LogoutCallbackProxy:Logout ``

## `` OnLeaderboardFlushed__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SessionName `` | `` FName `` | — | — |

`` /Script/OnlineSubsystemUtils.OnLeaderboardFlushed__DelegateSignature ``

## `` OnlineBeaconClient:ClientOnConnected ``

Вызывается на стороне сервера для открывания канала актора, который разрешит возникновение RPC
(НЕ ПЕРЕГРУЖАТЬ; используйте вместо этого OnConnected())

Результат — `` void ``.

Флаги — Final, RequiredAPI, Net, NetReliable, Native, Event, Private, NetClient.

`` /Script/OnlineSubsystemUtils.OnlineBeaconClient:ClientOnConnected ``

## `` OnlineConnectionResult__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ErrorCode `` | `` int32 `` | — | — |

`` /Script/OnlineSubsystemUtils.OnlineConnectionResult__DelegateSignature ``

## `` OnlineLogoutResult__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.OnlineLogoutResult__DelegateSignature ``

## `` OnlineProxyInAppCheckoutResult__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PurchaseStatus `` | `` EInAppPurchaseStatus `` | — | — |
| `` InAppPurchaseReceipt `` | `` FInAppPurchaseReceiptInfo2 `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.OnlineProxyInAppCheckoutResult__DelegateSignature ``

## `` OnlineProxyInAppReceiptsResult__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PurchaseStatus `` | `` EInAppPurchaseStatus `` | — | — |
| `` InAppPurchaseReceipts `` | `` TArray<FInAppPurchaseReceiptInfo2> `` | out, reference, const | — |

`` /Script/OnlineSubsystemUtils.OnlineProxyInAppReceiptsResult__DelegateSignature ``

## `` OnlineShowLoginUIResult__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.OnlineShowLoginUIResult__DelegateSignature ``

## `` OnlineTurnBasedMatchResult__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MatchID `` | `` FString `` | — | — |

`` /Script/OnlineSubsystemUtils.OnlineTurnBasedMatchResult__DelegateSignature ``

## `` PartyBeaconClient:ClientCancelReservationResponse ``

Ответ от сеанса хоста после выполнения запроса отмены

@param ReservationResponse ответ от сервера

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Public, NetClient.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ReservationResponse `` | `` TEnumAsByte<EPartyReservationResult::Type> `` | — | — |

`` /Script/OnlineSubsystemUtils.PartyBeaconClient:ClientCancelReservationResponse ``

## `` PartyBeaconClient:ClientReservationResponse ``

Ответ от сеанса хоста после выполнения запроса резервирования

@param ReservationResponse ответ от сервера

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Public, NetClient.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ReservationResponse `` | `` TEnumAsByte<EPartyReservationResult::Type> `` | — | — |

`` /Script/OnlineSubsystemUtils.PartyBeaconClient:ClientReservationResponse ``

## `` PartyBeaconClient:ClientSendReservationFull ``

Ответ от сеанса хоста, сообщающий, что резервирование заполнено

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Public, NetClient.

`` /Script/OnlineSubsystemUtils.PartyBeaconClient:ClientSendReservationFull ``

## `` PartyBeaconClient:ClientSendReservationUpdates ``

Ответ от сеанса хоста, сообщающий, что счётчик резервирования изменился

@param NumRemainingReservations число ячеек, оставшееся до заполнения сеанса

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Public, NetClient.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumRemainingReservations `` | `` int32 `` | — | — |

`` /Script/OnlineSubsystemUtils.PartyBeaconClient:ClientSendReservationUpdates ``

## `` PartyBeaconClient:ServerAddOrUpdateReservationRequest ``

Отправить на сервер информацию о запросе на добавление или обновление при резервировании

@param SessionId Идентификатор ожидаемого сеанса на другом конце (значение должно совпадать)
@param ReservationUpdate Запрос на резервирование в статусе ожидания, отправленный на сервер

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SessionId `` | `` FString `` | — | — |
| `` Reservation `` | `` FPartyReservation `` | reference, const | — |

`` /Script/OnlineSubsystemUtils.PartyBeaconClient:ServerAddOrUpdateReservationRequest ``

## `` PartyBeaconClient:ServerCancelReservationRequest ``

Дать серверу команду отменить ожидающие или существующие резервирования.

@param PartyLeader Идентификатор лидера группы, для которого отменяется резервирование

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PartyLeader `` | `` FUniqueNetIdRepl `` | reference, const | — |

`` /Script/OnlineSubsystemUtils.PartyBeaconClient:ServerCancelReservationRequest ``

## `` PartyBeaconClient:ServerRemoveMemberFromReservationRequest ``

Отправить на сервер информацию об удалении элементов из списка резервирования

@param SessionId Идентификатор ожидаемого сеанса на другом конце (значение должно совпадать)
@param ReservationUpdate Запрос на резервирование в статусе ожидания, отправленный на сервер

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SessionId `` | `` FString `` | — | — |
| `` ReservationUpdate `` | `` FPartyReservation `` | reference, const | — |

`` /Script/OnlineSubsystemUtils.PartyBeaconClient:ServerRemoveMemberFromReservationRequest ``

## `` PartyBeaconClient:ServerReservationRequest ``

Отправить на сервер информацию о запросе на резервирование

@param SessionId Идентификатор ожидаемого сеанса на другом конце (значение должно совпадать)
@param Reservation Запрос на резервирование в статусе ожидания, отправленный на сервер

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SessionId `` | `` FString `` | — | — |
| `` Reservation `` | `` FPartyReservation `` | reference, const | — |

`` /Script/OnlineSubsystemUtils.PartyBeaconClient:ServerReservationRequest ``

## `` PartyBeaconClient:ServerUpdateReservationRequest ``

Отправить на сервер информацию о запросе на обновление при резервировании

@param SessionId Идентификатор ожидаемого сеанса на другом конце (значение должно совпадать)
@param ReservationUpdate Запрос на резервирование в статусе ожидания, отправленный на сервер

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SessionId `` | `` FString `` | — | — |
| `` ReservationUpdate `` | `` FPartyReservation `` | reference, const | — |

`` /Script/OnlineSubsystemUtils.PartyBeaconClient:ServerUpdateReservationRequest ``

## `` QuitMatchCallbackProxy:QuitMatch ``

Выход из пошагового матча

Результат — `` UQuitMatchCallbackProxy* ``.

Категория — Online|TurnBased.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` MatchID `` | `` FString `` | — | — |
| `` Outcome `` | `` TEnumAsByte<EMPMatchOutcome::Outcome> `` | — | — |
| `` TurnTimeoutInSeconds `` | `` int32 `` | — | — |

`` /Script/OnlineSubsystemUtils.QuitMatchCallbackProxy:QuitMatch ``

## `` ShowLoginUICallbackProxy:ShowExternalLoginUI ``

Показывает интерфейс для входа в активную в данный момент подсистему Online Subsystem, если подсистема поддерживает интерфейс для входа.

Результат — `` UShowLoginUICallbackProxy* ``.

Категория — Online.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` InPlayerController `` | `` APlayerController* `` | — | — |

`` /Script/OnlineSubsystemUtils.ShowLoginUICallbackProxy:ShowExternalLoginUI ``

## `` SpectatorBeaconClient:ClientCancelReservationResponse ``

Ответ от сеанса хоста после выполнения запроса отмены

@param ReservationResponse ответ от сервера

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Public, NetClient.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ReservationResponse `` | `` TEnumAsByte<ESpectatorReservationResult::Type> `` | — | — |

`` /Script/OnlineSubsystemUtils.SpectatorBeaconClient:ClientCancelReservationResponse ``

## `` SpectatorBeaconClient:ClientReservationResponse ``

Ответ от сеанса хоста после выполнения запроса резервирования

@param ReservationResponse ответ от сервера

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Public, NetClient.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ReservationResponse `` | `` TEnumAsByte<ESpectatorReservationResult::Type> `` | — | — |

`` /Script/OnlineSubsystemUtils.SpectatorBeaconClient:ClientReservationResponse ``

## `` SpectatorBeaconClient:ClientSendReservationFull ``

Ответ от сеанса хоста, сообщающий, что резервирование заполнено

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Public, NetClient.

`` /Script/OnlineSubsystemUtils.SpectatorBeaconClient:ClientSendReservationFull ``

## `` SpectatorBeaconClient:ClientSendReservationUpdates ``

Ответ от сеанса хоста, сообщающий, что счётчик резервирования изменился

@param NumRemainingReservations число ячеек, оставшееся до заполнения сеанса

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Public, NetClient.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumRemainingReservations `` | `` int32 `` | — | — |

`` /Script/OnlineSubsystemUtils.SpectatorBeaconClient:ClientSendReservationUpdates ``

## `` SpectatorBeaconClient:ServerCancelReservationRequest ``

Дать серверу команду отменить ожидающие или существующие резервирования.

@param Идентификатор зрителя, для которого отменяется резервирование

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Spectator `` | `` FUniqueNetIdRepl `` | reference, const | — |

`` /Script/OnlineSubsystemUtils.SpectatorBeaconClient:ServerCancelReservationRequest ``

## `` SpectatorBeaconClient:ServerReservationRequest ``

Отправить на сервер информацию о запросе на резервирование

@param SessionId Идентификатор ожидаемого сеанса на другом конце (значение должно совпадать)
@param Reservation Запрос на резервирование в статусе ожидания, отправленный на сервер

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SessionId `` | `` FString `` | — | — |
| `` Reservation `` | `` FSpectatorReservation `` | reference, const | — |

`` /Script/OnlineSubsystemUtils.SpectatorBeaconClient:ServerReservationRequest ``

## `` TestBeaconClient:ClientPing ``

Отправить прямой RPC клиенту

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Public, NetClient.

`` /Script/OnlineSubsystemUtils.TestBeaconClient:ClientPing ``

## `` TestBeaconClient:ServerPong ``

Отправить обратный RPC хосту

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Public, NetServer, NetValidate.

`` /Script/OnlineSubsystemUtils.TestBeaconClient:ServerPong ``

## `` TurnBasedBlueprintLibrary:GetIsMyTurn ``

выход

Результат — `` void ``.

Категория — Online|TurnBased.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` MatchID `` | `` FString `` | — | — |
| `` bIsMyTurn `` | `` bool `` | out | — |

`` /Script/OnlineSubsystemUtils.TurnBasedBlueprintLibrary:GetIsMyTurn ``

## `` TurnBasedBlueprintLibrary:GetMyPlayerIndex ``

выход

Результат — `` void ``.

Категория — Online|TurnBased.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` MatchID `` | `` FString `` | — | — |
| `` PlayerIndex `` | `` int32 `` | out | — |

`` /Script/OnlineSubsystemUtils.TurnBasedBlueprintLibrary:GetMyPlayerIndex ``

## `` TurnBasedBlueprintLibrary:GetPlayerDisplayName ``

выход

Результат — `` void ``.

Категория — Online|TurnBased.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` MatchID `` | `` FString `` | — | — |
| `` PlayerIndex `` | `` int32 `` | — | — |
| `` PlayerDisplayName `` | `` FString `` | out | — |

`` /Script/OnlineSubsystemUtils.TurnBasedBlueprintLibrary:GetPlayerDisplayName ``

## `` TurnBasedBlueprintLibrary:RegisterTurnBasedMatchInterfaceObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Online|TurnBased.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` Object `` | `` UObject* `` | — | — |

`` /Script/OnlineSubsystemUtils.TurnBasedBlueprintLibrary:RegisterTurnBasedMatchInterfaceObject ``

## `` VoipListenerSynthComponent:IsIdling ``

Потокобезопасный способ узнать наличие буферизованных пакетов аудиосигналов для воспроизведения в этом компоненте синтезатора.
Эта функция используется голосовым движком для очистки звуков голоса, когда звук не воспроизводится
для освобождения места под воспроизведение других звуков.

@returns Возвращает true, если у этого компонента синтезатора нет звука для воспроизведения.

Результат — `` bool ``.

Категория — Audio|Voice|Sender.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/OnlineSubsystemUtils.VoipListenerSynthComponent:IsIdling ``

