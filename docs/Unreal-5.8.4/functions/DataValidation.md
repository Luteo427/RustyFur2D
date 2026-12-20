# DataValidation

[Все модули](README.md)

## `` EditorValidatorBase:AssetFails ``

Помечает проверку как неудачную и добавляет сообщение об ошибке.

Результат — `` void ``.

Категория — Asset Validation.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAsset `` | `` UObject* `` | const | — |
| `` InMessage `` | `` FText `` | out, reference, const | — |

`` /Script/DataValidation.EditorValidatorBase:AssetFails ``

## `` EditorValidatorBase:AssetPasses ``

Помечает проверку как успешную. В противном случае валидатор сообщит, что ресурс не был проверен.

Результат — `` void ``.

Категория — Asset Validation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAsset `` | `` UObject* `` | const | — |

`` /Script/DataValidation.EditorValidatorBase:AssetPasses ``

## `` EditorValidatorBase:AssetWarning ``

Добавляет сообщение к этой проверке, но не помечает её как неудачную.

Результат — `` void ``.

Категория — Asset Validation.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAsset `` | `` UObject* `` | const | — |
| `` InMessage `` | `` FText `` | out, reference, const | — |

`` /Script/DataValidation.EditorValidatorBase:AssetWarning ``

## `` EditorValidatorBase:GetValidationResult ``

В метаданных движка назначение этой функции не описано.

Результат — `` EDataValidationResult ``.

Категория — Asset Validation.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/DataValidation.EditorValidatorBase:GetValidationResult ``

## `` EditorValidatorBase:K2_CanValidate ``

Переопределить, чтобы определить возможность использования этого валидатора в данном случае

Результат — `` bool ``.

Категория — Asset Validation.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InUsecase `` | `` EDataValidationUsecase `` | const | — |

`` /Script/DataValidation.EditorValidatorBase:K2_CanValidate ``

## `` EditorValidatorBase:K2_CanValidateAsset ``

Переопределить, чтобы определить возможность проверки данного ресурса с помощью этого валидатора

Результат — `` bool ``.

Категория — Asset Validation.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAsset `` | `` UObject* `` | — | — |

`` /Script/DataValidation.EditorValidatorBase:K2_CanValidateAsset ``

## `` EditorValidatorBase:K2_ValidateLoadedAsset ``

Переопределить эту функцию в схеме для проверки ресурсов

Результат — `` EDataValidationResult ``.

Категория — Asset Validation.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAsset `` | `` UObject* `` | — | — |

`` /Script/DataValidation.EditorValidatorBase:K2_ValidateLoadedAsset ``

## `` EditorValidatorSubsystem:AddValidator ``

Добавляет в список валидатор, подтверждающий уникальность экземпляра

Результат — `` void ``.

Категория — Validation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValidator `` | `` UEditorValidatorBase* `` | — | — |

`` /Script/DataValidation.EditorValidatorSubsystem:AddValidator ``

## `` EditorValidatorSubsystem:IsAssetValid ``

Загружает объект, на который ссылается предоставленные AssetData, и выполняет на нём зарегистрированные валидаторы.
Ничего не добавляет к вкладкам FMessageLog.
@return Возвращает Valid, если объект, на который указывают AssetData, содержит допустимые значения; Invalid, если объект содержит недопустимые данные или не существует; NotValidated, если проверка объекта не проводилась

Результат — `` EDataValidationResult ``.

Категория — Asset Validation.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |
| `` ValidationErrors `` | `` TArray<FText> `` | out | — |
| `` ValidationWarnings `` | `` TArray<FText> `` | out | — |
| `` InValidationUsecase `` | `` EDataValidationUsecase `` | const | — |

`` /Script/DataValidation.EditorValidatorSubsystem:IsAssetValid ``

## `` EditorValidatorSubsystem:IsObjectValid ``

Запускает зарегистрированные валидаторы на указанном объекте.
Ничего не добавляет к вкладкам FMessageLog.
@return Valid, если объект содержит допустимые данные; Invalid, если содержит недействительные данные; NotValidated, если проверка объекта не проводилась

Результат — `` EDataValidationResult ``.

Категория — Asset Validation.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObject `` | `` UObject* `` | — | — |
| `` ValidationErrors `` | `` TArray<FText> `` | out | — |
| `` ValidationWarnings `` | `` TArray<FText> `` | out | — |
| `` InValidationUsecase `` | `` EDataValidationUsecase `` | const | — |

`` /Script/DataValidation.EditorValidatorSubsystem:IsObjectValid ``

## `` EditorValidatorSubsystem:RemoveValidator ``

Удаляет компонент проверки
Необходимо вызывать при завершении работы модуля, если добавлен компонент проверки.

Результат — `` void ``.

Категория — Validation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValidator `` | `` UEditorValidatorBase* `` | — | — |

`` /Script/DataValidation.EditorValidatorSubsystem:RemoveValidator ``

## `` EditorValidatorSubsystem:ValidateAssetsWithSettings ``

Вызывается для проверки ресурсов из интерфейса или консольной программы.
Загружает указанные ресурсы и запускает на них все зарегистрированные валидаторы.
Заполняет журнал сообщений ошибками и предупреждениями с интерактивными ссылками.
@param InSettings Структура, передающая контекст и настройки для ValidateAssetsWithSettings.
@param OutResults Более подробная информация о результатах работы команды проверки ресурсов.
@returns Возвращает количество ресурсов с ошибками или предупреждениями, возникшими в ходе проверки

Результат — `` int32 ``.

Категория — Asset Validation.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetDataList `` | `` TArray<FAssetData> `` | out, reference, const | — |
| `` InSettings `` | `` FValidateAssetsSettings `` | out, reference, const | — |
| `` OutResults `` | `` FValidateAssetsResults `` | out | — |

`` /Script/DataValidation.EditorValidatorSubsystem:ValidateAssetsWithSettings ``

## `` EditorValidatorSubsystem:ValidateChangelist ``

Вызывается для проверки ресурсов из интерфейса или консольной программы.
Загружает указанные ресурсы и запускает на них все зарегистрированные валидаторы.
Заполняет журнал сообщений ошибками и предупреждениями с интерактивными ссылками.
@param InSettings Структура, передающая контекст и настройки для ValidateAssetsWithSettings.
@param OutResults Более подробная информация о результатах работы команды проверки ресурсов.
@returns Возвращает результаты проверки для самого объекта списка изменений

Результат — `` EDataValidationResult ``.

Категория — Asset Validation.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChangelist `` | `` UDataValidationChangelist* `` | — | — |
| `` InSettings `` | `` FValidateAssetsSettings `` | out, reference, const | — |
| `` OutResults `` | `` FValidateAssetsResults `` | out | — |

`` /Script/DataValidation.EditorValidatorSubsystem:ValidateChangelist ``

## `` EditorValidatorSubsystem:ValidateChangelists ``

В метаданных движка назначение этой функции не описано.

Результат — `` EDataValidationResult ``.

Категория — Asset Validation.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChangelists `` | `` TArray<UDataValidationChangelist*> `` | const | — |
| `` InSettings `` | `` FValidateAssetsSettings `` | out, reference, const | — |
| `` OutResults `` | `` FValidateAssetsResults `` | out | — |

`` /Script/DataValidation.EditorValidatorSubsystem:ValidateChangelists ``

