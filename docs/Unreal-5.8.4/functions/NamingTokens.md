# NamingTokens

[Все модули](README.md)

## `` NamingTokens:GetCurrentDateTime ``

Получить текущую дату и время. По умолчанию используются общие данные, чтобы результат был одинаковым при каждом запуске.

Результат — `` FDateTime ``.

Категория — NamingTokens.

Флаги — RequiredAPI, Native, Event, Public, HasDefaults, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/NamingTokens.NamingTokens:GetCurrentDateTime ``

## `` NamingTokens:IsPrivateNamespace ``

Если это пространство имён является частным.

Результат — `` bool ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/NamingTokens.NamingTokens:IsPrivateNamespace ``

## `` NamingTokens:OnPostEvaluate ``

Вызывается после расчёта. Используется при очистке.

Результат — `` void ``.

Категория — NamingTokens.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent.

`` /Script/NamingTokens.NamingTokens:OnPostEvaluate ``

## `` NamingTokens:OnPreEvaluate ``

Вызывается перед расчётом. Позволяет задать для каждого расчёта токена непротиворечивые данные.

Это важно при работе с временно чувствительными данными, которые могут меняться при расчёте
нескольких токенов в строке, например для таймера высокого разрешения.

@param InEvaluationData Содержит типовые данные для совместного использования для этого расчёта.

Результат — `` void ``.

Категория — NamingTokens.

Флаги — RequiredAPI, Native, Event, Protected, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEvaluationData `` | `` FNamingTokensEvaluationData `` | out, reference, const | — |

`` /Script/NamingTokens.NamingTokens:OnPreEvaluate ``

## `` NamingTokens:ProcessTokenTemplateFunction ``

Функция шаблона для динамического создания графов подкласса из соответствующей сигнатуры.

Результат — `` FText ``.

Флаги — Final, Native, Private.

`` /Script/NamingTokens.NamingTokens:ProcessTokenTemplateFunction ``

## `` NamingTokensEngineSubsystem:ClearCachedNamingTokens ``

Очищает все текущие кэшированные токены имён. Они будут загружаться по требованию, когда необходимо.
Это поможет избежать перезапуска редактора, если пространство имён будет изменено в ресурсе схемы и требуется, чтобы старое пространство имён не имело к нему доступа.

Результат — `` void ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/NamingTokens.NamingTokensEngineSubsystem:ClearCachedNamingTokens ``

## `` NamingTokensEngineSubsystem:EvaluateTokenList ``

После получения списка токенов возвращает список всех найденных токенов и их значений.

@param InTokenList Список необработанных токенов. Токены могут содержать своё пространство имён, но не включают скобки.
@param InFilter [необязательно] Фильтр для выбора пространств имён, которые будут использоваться.
@param InContexts [необязательно] Контекстные объекты для передачи в токены имён.

@return Возвращает данные вычисления для каждого токена.

Результат — `` TArray<FNamingTokenValueData> ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTokenList `` | `` TArray<FString> `` | out, reference, const | — |
| `` InFilter `` | `` FNamingTokenFilterArgs `` | out, reference, const | — |
| `` InContexts `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/NamingTokens.NamingTokensEngineSubsystem:EvaluateTokenList ``

## `` NamingTokensEngineSubsystem:EvaluateTokenString ``

Проанализировать и рассчитать строку с токенами.

@param InTokenString Строка, содержащая необработанные токены.
@param InFilter [необязательно] Фильтр для выбора пространств имён, которые будут использоваться.
@param InContexts [необязательно] Контекстные объекты для передачи в токены имён.

@return Возвращает результат рассчётов.

Результат — `` FNamingTokenResultData ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTokenString `` | `` FString `` | — | — |
| `` InFilter `` | `` FNamingTokenFilterArgs `` | out, reference, const | — |
| `` InContexts `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/NamingTokens.NamingTokensEngineSubsystem:EvaluateTokenString ``

## `` NamingTokensEngineSubsystem:EvaluateTokenText ``

Проанализировать и рассчитать текст с токенами.

@param InTokenText Текст, содержащий необработанные токены.
@param InFilter [необязательно] Фильтр для выбора пространств имён, которые будут использоваться.
@param InContexts [необязательно] Контекстные объекты для передачи в токены имён.

@return Возвращает результат рассчётов.

Результат — `` FNamingTokenResultData ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTokenText `` | `` FText `` | out, reference, const | — |
| `` InFilter `` | `` FNamingTokenFilterArgs `` | out, reference, const | — |
| `` InContexts `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/NamingTokens.NamingTokensEngineSubsystem:EvaluateTokenText ``

## `` NamingTokensEngineSubsystem:GetAllNamespaces ``

Получить все обнаруженные пространства имён.

Результат — `` TArray<FString> ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIncludePrivateNamespaces `` | `` bool `` | — | `` false `` |

`` /Script/NamingTokens.NamingTokensEngineSubsystem:GetAllNamespaces ``

## `` NamingTokensEngineSubsystem:GetGlobalNamespaces ``

Извлечь зарегистрированные глобальные пространства имён.

Результат — `` TArray<FString> ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/NamingTokens.NamingTokensEngineSubsystem:GetGlobalNamespaces ``

## `` NamingTokensEngineSubsystem:GetMultipleNamingTokens ``

Поиск нескольких токенов имён в нескольких пространствах имён.

@param InNamespaces Массив всех пространств имён токенов.
@return Возвращает массив соответствующих объектов токенов.

Результат — `` TArray<UNamingTokens*> ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNamespaces `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/NamingTokens.NamingTokensEngineSubsystem:GetMultipleNamingTokens ``

## `` NamingTokensEngineSubsystem:GetNamingTokens ``

Поиск токенов имён в заданном пространстве имён. Поиск сначала проводится в кэше,
затем среди исходных классов и, наконец, в классах Blueprint. Чтобы сбросить кэш и принудительно выполнить полный поиск,
вызовите функцию ClearCachedNamingTokens.

@param InNamespace Пространство имён токенов.
@return Возвращает найденный объект токенов имён или nullptr.

Результат — `` UNamingTokens* ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNamespace `` | `` FString `` | — | — |

`` /Script/NamingTokens.NamingTokensEngineSubsystem:GetNamingTokens ``

## `` NamingTokensEngineSubsystem:GetNamingTokensNative ``

Поиск токенов именования в пространстве имён. Сначала будет выполнен поиск в кэшированных
токенах именования, а затем в исходных классах. Вызвать ClearCachedNamingTokens для сброса кэша
и применения полного поиска.

@param InNamespace Пространство имён токенов.
@return Найденный объект токенов именования, либо nullptr.

Результат — `` UNamingTokens* ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNamespace `` | `` FString `` | — | — |

`` /Script/NamingTokens.NamingTokensEngineSubsystem:GetNamingTokensNative ``

## `` NamingTokensEngineSubsystem:IsGlobalNamespaceRegistered ``

Проверяет, зарегистрировано ли пространство имён глобально.

Результат — `` bool ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNamespace `` | `` FString `` | — | — |

`` /Script/NamingTokens.NamingTokensEngineSubsystem:IsGlobalNamespaceRegistered ``

## `` NamingTokensEngineSubsystem:RegisterGlobalNamespace ``

Регистрировать токены как глобальное пространство имён. Это избавляет от необходимости включать пространство имён в строку токена.
@param InNamespace Пространство имён регистрируемых токенов.

Результат — `` void ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNamespace `` | `` FString `` | — | — |

`` /Script/NamingTokens.NamingTokensEngineSubsystem:RegisterGlobalNamespace ``

## `` NamingTokensEngineSubsystem:UnregisterGlobalNamespace ``

Удалить токены из глобального пространства имён.
@param InNamespace Пространство имён токенов, для которых отменяется регистрация.

Результат — `` void ``.

Категория — NamingTokens.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNamespace `` | `` FString `` | — | — |

`` /Script/NamingTokens.NamingTokensEngineSubsystem:UnregisterGlobalNamespace ``

