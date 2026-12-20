# MetaHumanSDKEditor

[Все модули](README.md)

## `` MetaHumanAssetManager:CreateArchive ``

Упаковывает описанный ресурс MetaHuman (включая зависимости) в ZIP-файл

@param Assets — ресурсы MetaHuman, подлежащие упаковке
@param ArchivePath — файл для упаковки пакета
@return — был ли архив успешно создан

Результат — `` bool ``.

Категория — MetaHuman | AssetManager.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Assets `` | `` TArray<FMetaHumanAssetDescription> `` | out, reference, const | — |
| `` ArchivePath `` | `` FString `` | — | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetManager:CreateArchive ``

## `` MetaHumanAssetManager:FindAssetsForPackaging ``

Находит все ресурсы в проекте, подходящие по типу и расположенные в нужном месте для объединения в пакет

@param AssetType Тип ресурса для поиска
@return Найденные ресурсы

Результат — `` TArray<FMetaHumanAssetDescription> ``.

Категория — MetaHuman | AssetManager.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetType `` | `` EMetaHumanAssetType `` | — | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetManager:FindAssetsForPackaging ``

## `` MetaHumanAssetManager:IsAssetOfType ``

Выполняет простую проверку типа и расположения ресурса, чтобы определить, может ли он быть
корневым ресурсом для указанного типа ресурса MetaHuman.

@param RootPackage Корневой пакет проверяемого ресурса
@param AssetType Тип проверяемого ресурса
@return Возвращает информацию о том, является ли ресурс допустимым для упаковки в рамках указанного типа

Результат — `` bool ``.

Категория — MetaHuman | AssetManager.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootPackage `` | `` FName `` | out, reference, const | — |
| `` AssetType `` | `` EMetaHumanAssetType `` | — | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetManager:IsAssetOfType ``

## `` MetaHumanAssetManager:UpdateAssetDependencies ``

Обновляет сохранённые зависимости пакета для ресурса MetaHuman

@param Asset Обновляемый ресурс MetaHuman

Результат — `` FMetaHumanAssetDescription ``.

Категория — MetaHuman | AssetManager.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` FMetaHumanAssetDescription `` | out, reference | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetManager:UpdateAssetDependencies ``

## `` MetaHumanAssetManager:UpdateAssetDetails ``

Обновляет сохранённые сведения для ресурса MetaHuman

@param Asset Обновляемый ресурс MetaHuman

Результат — `` FMetaHumanAssetDescription ``.

Категория — MetaHuman | AssetManager.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` FMetaHumanAssetDescription `` | out, reference | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetManager:UpdateAssetDetails ``

## `` MetaHumanAssetReport:AddError ``

Добавляет сообщение для пользователя, которое будет отображаться в отчёте. В результате отчёт будет помечен как содержащий предупреждения и как
неудавшийся.

@param Message Локализованное сообщение об ошибке

Результат — `` void ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Message `` | `` FMetaHumanAssetReportItem `` | out, reference, const | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:AddError ``

## `` MetaHumanAssetReport:AddInfo ``

Добавляет сообщение для пользователя, которое будет отображаться в отчёте. В результате отчёт не будет помечен как содержащий предупреждения или как
неудавшийся.

@param Message Локализованное информационное сообщение

Результат — `` void ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Message `` | `` FMetaHumanAssetReportItem `` | out, reference, const | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:AddInfo ``

## `` MetaHumanAssetReport:AddVerbose ``

Добавляет сообщение для пользователя, которое будет отображаться в отчёте. В результате отчёт не будет помечен как содержащий предупреждения или как
неудавшийся и он будет отклонён, если SetVerbose не вызывается со значением true

@param Message Локализованное информационное сообщение

Результат — `` void ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Message `` | `` FMetaHumanAssetReportItem `` | out, reference, const | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:AddVerbose ``

## `` MetaHumanAssetReport:AddWarning ``

Добавляет сообщение для пользователя, которое будет отображаться в отчёте. В результате отчёт не будет помечен как содержащий предупреждения, но
не как неудавшийся.

@param Message Локализованное предупредительное сообщение

Результат — `` void ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Message `` | `` FMetaHumanAssetReportItem `` | out, reference, const | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:AddWarning ``

## `` MetaHumanAssetReport:GenerateHtmlReport ``

Создаёт HTML-представление отчёта

Результат — `` FString ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:GenerateHtmlReport ``

## `` MetaHumanAssetReport:GenerateJsonReport ``

Создаёт JSON-представление отчёта

Результат — `` FString ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:GenerateJsonReport ``

## `` MetaHumanAssetReport:GenerateRawReport ``

Создаёт обычное текстовое представление отчёта

Результат — `` FString ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:GenerateRawReport ``

## `` MetaHumanAssetReport:GenerateRichTextReport ``

Создаёт представление отчёта, подходящее для использования в элементе управления SRichText.

Результат — `` FText ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:GenerateRichTextReport ``

## `` MetaHumanAssetReport:GetReportResult ``

Определяет, указывает отчёт выполнение операции как успешное или нет

Результат — `` EMetaHumanOperationResult ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:GetReportResult ``

## `` MetaHumanAssetReport:HasWarnings ``

Определить, содержит отчёт неинформационные сообщения или нет

Результат — `` bool ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:HasWarnings ``

## `` MetaHumanAssetReport:SetSilent ``

Подавление регистрации сообщений в отчете

Результат — `` void ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` bool `` | const | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:SetSilent ``

## `` MetaHumanAssetReport:SetSubject ``

Задать субъект для отчёта — обычно это название тестируемого или импортируемого ресурса.

@param InSubject Название, которое будет указано в заголовке отчёта

Результат — `` void ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSubject `` | `` FString `` | — | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:SetSubject ``

## `` MetaHumanAssetReport:SetVerbose ``

Указывает, включать подробные сведения в отчёт или нет

Результат — `` void ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` bool `` | const | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:SetVerbose ``

## `` MetaHumanAssetReport:SetWarningsAsErrors ``

Указать, должны предупреждения передаваться как ошибки или нет

Результат — `` void ``.

Категория — MetaHuman SDK | Reports.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` bool `` | const | — |

`` /Script/MetaHumanSDKEditor.MetaHumanAssetReport:SetWarningsAsErrors ``

## `` MetaHumanTDSUtils:AcquireTdsAccount ``

Получает учётную запись TDS и задаёт код обмена, используемый для аутентификации.

@param InTemplateHost Адрес службы TDS
@param InTemplateName Название шаблона учётной записи TDS
@param InClientId Идентификатор приложения службы для цели. Установить пустое значение для использования значения по умолчанию
@return Идентификатор учётной записи TDS.

Результат — `` FString ``.

Категория — MetaHuman|TDS.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTemplateHost `` | `` FString `` | — | — |
| `` InTemplateName `` | `` FString `` | — | — |
| `` InClientId `` | `` FString `` | — | — |

`` /Script/MetaHumanSDKEditor.MetaHumanTDSUtils:AcquireTdsAccount ``

## `` MetaHumanTDSUtils:ReleaseTdsAccount ``

Выпускает учётную запись обратно в пул.

@param InTemplateHost        Адрес службы TDS
@param InAccountId   Идентификатор учётной записи для освобождения
@return Возвращает значение true, если учётная запись освобождена, в противном случае — false.

Результат — `` bool ``.

Категория — MetaHuman|TDS.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTemplateHost `` | `` FString `` | — | — |
| `` InAccountId `` | `` FString `` | — | — |

`` /Script/MetaHumanSDKEditor.MetaHumanTDSUtils:ReleaseTdsAccount ``

## `` MetaHumanVerificationRuleBase:Verify ``

Применяет правило к ресурсу и обновляет отчёт о проверке

@param ToVerify — корневой объект UObject проверяемого ресурса
@param Report — отчёт, который должен быть обновлён результатами тестов
@param Options — параметр проверки для использования при генерировании отчёта

Результат — `` void ``.

Категория — MetaHuman SDK | Verification.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ToVerify `` | `` UObject* `` | const | — |
| `` Report `` | `` UMetaHumanAssetReport* `` | — | — |
| `` Options `` | `` FMetaHumanVerificationOptions `` | out, reference, const | — |

`` /Script/MetaHumanSDKEditor.MetaHumanVerificationRuleBase:Verify ``

## `` MetaHumanVerificationRuleCollection:AddVerificationRule ``

Добавляет правило в эту коллекцию

Результат — `` void ``.

Категория — MetaHuman SDK | Verification.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Rule `` | `` UMetaHumanVerificationRuleBase* `` | — | — |

`` /Script/MetaHumanSDKEditor.MetaHumanVerificationRuleCollection:AddVerificationRule ``

## `` MetaHumanVerificationRuleCollection:ApplyAllRules ``

Запускает все зарегистрированные правила относительно цели. Компилирует результаты в OutReport.

@param Target Корневой объект UObject проверяемого ресурса
@param Report Отчёт, который должен быть обновлён результатами тестов
@param Options Структура параметров, которая может содержать соответствующие параметры для правила проверки

Результат — `` UMetaHumanAssetReport* ``.

Категория — MetaHuman SDK | Verification.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Target `` | `` UObject* `` | const | — |
| `` Report `` | `` UMetaHumanAssetReport* `` | — | — |
| `` Options `` | `` FMetaHumanVerificationOptions `` | out, reference, const | — |

`` /Script/MetaHumanSDKEditor.MetaHumanVerificationRuleCollection:ApplyAllRules ``

