# TakesCore

[Все модули](README.md)

## `` TakeMetaData:GenerateAssetPath ``

Создать желаемый путь к ресурсу для метаданных этого дубля

Результат — `` FString ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathFormatString `` | `` FString `` | — | — |
| `` InContext `` | `` UTakeRecorderNamingTokensContext* `` | — | `` None `` |

`` /Script/TakesCore.TakeMetaData:GenerateAssetPath ``

## `` TakeMetaData:GetDescription ``

@return Возвращает пользовательское описание этого дубля

Результат — `` FString ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetDescription ``

## `` TakeMetaData:GetDuration ``

@return Длительность этого дубля

Результат — `` FFrameTime ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetDuration ``

## `` TakeMetaData:GetFrameRate ``

@return Частота кадров этого дубля

Результат — `` FFrameRate ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakesCore.TakeMetaData:GetFrameRate ``

## `` TakeMetaData:GetFrameRateFromTimecode ``

@return При получении частоты кадров из временного кода

Результат — `` bool ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetFrameRateFromTimecode ``

## `` TakeMetaData:GetLevelOrigin ``

@return Карта, используемая для создания этой записи

Результат — `` ULevel* ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetLevelOrigin ``

## `` TakeMetaData:GetLevelPath ``

@return Возвращает AssetPath уровня, используемый для создания записанного видеоряда

Результат — `` FString ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetLevelPath ``

## `` TakeMetaData:GetPresetOrigin ``

@return Заготовка, на которой изначально был основан дубль

Результат — `` UTakePreset* ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetPresetOrigin ``

## `` TakeMetaData:GetSlate ``

@return Планшет для этого дубля

Результат — `` FString ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetSlate ``

## `` TakeMetaData:GetTakeNumber ``

@return Номер этого дубля

Результат — `` int32 ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetTakeNumber ``

## `` TakeMetaData:GetTimecodeIn ``

@return Временной код начала этого дубля

Результат — `` FTimecode ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetTimecodeIn ``

## `` TakeMetaData:GetTimecodeOut ``

@return Временной код окончания этого дубля

Результат — `` FTimecode ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetTimecodeOut ``

## `` TakeMetaData:GetTimestamp ``

@return Временная метка этого дубля

Результат — `` FDateTime ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:GetTimestamp ``

## `` TakeMetaData:IsLocked ``

Проверить блокировку этого дубля

Результат — `` bool ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:IsLocked ``

## `` TakeMetaData:Lock ``

Заблокировать этот дубль, чтобы он стал доступен только для чтения

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakesCore.TakeMetaData:Lock ``

## `` TakeMetaData:Recorded ``

Проверить запись (а не
настройку для записи) этого дубля

Результат — `` bool ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeMetaData:Recorded ``

## `` TakeMetaData:SetDescription ``

Задать предоставленное пользователем описание этого дубля
@note: Доступно только для незаблокированных дублей

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDescription `` | `` FString `` | — | — |

`` /Script/TakesCore.TakeMetaData:SetDescription ``

## `` TakeMetaData:SetDuration ``

Задать длительность этого дубля
@note: Доступно только для незаблокированных дублей

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDuration `` | `` FFrameTime `` | — | — |

`` /Script/TakesCore.TakeMetaData:SetDuration ``

## `` TakeMetaData:SetFrameRate ``

Задать частоту кадров этого дубля
@note: Доступно только для незаблокированных дублей

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrameRate `` | `` FFrameRate `` | — | — |

`` /Script/TakesCore.TakeMetaData:SetFrameRate ``

## `` TakeMetaData:SetFrameRateFromTimecode ``

Задать, если частота кадров получена из временного кода

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFromTimecode `` | `` bool `` | — | — |

`` /Script/TakesCore.TakeMetaData:SetFrameRateFromTimecode ``

## `` TakeMetaData:SetLevelOrigin ``

Задать карту, используемую для создания этой записи

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelOrigin `` | `` ULevel* `` | — | — |

`` /Script/TakesCore.TakeMetaData:SetLevelOrigin ``

## `` TakeMetaData:SetPresetOrigin ``

Задать готовые настройки, используемые для этого дубля
@note: Доступно только для незаблокированных дублей

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPresetOrigin `` | `` UTakePreset* `` | — | — |

`` /Script/TakesCore.TakeMetaData:SetPresetOrigin ``

## `` TakeMetaData:SetSlate ``

Установить Slate для этого дубля и сбросить его номер на 1
@param bEmitChanged Отправлять уведомление о событии изменения Slate
@note: Доступно только для незаблокированных дублей

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSlate `` | `` FString `` | — | — |
| `` bEmitChanged `` | `` bool `` | — | `` true `` |

`` /Script/TakesCore.TakeMetaData:SetSlate ``

## `` TakeMetaData:SetTakeNumber ``

Задать номер для этого дубля. Номера дублей всегда >= 1.
@param bEmitChanged Отправлять уведомление о событии изменения номера дубля
@note: Доступно только для незаблокированных дублей

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTakeNumber `` | `` int32 `` | — | — |
| `` bEmitChanged `` | `` bool `` | — | `` true `` |

`` /Script/TakesCore.TakeMetaData:SetTakeNumber ``

## `` TakeMetaData:SetTimecodeIn ``

Задать временной код этого дубля на входе
@note: Доступно только для незаблокированных дублей

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTimecodeIn `` | `` FTimecode `` | — | — |

`` /Script/TakesCore.TakeMetaData:SetTimecodeIn ``

## `` TakeMetaData:SetTimecodeOut ``

Задать временной код этого дубля на выходе
@note: Доступно только для незаблокированных дублей

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTimecodeOut `` | `` FTimecode `` | — | — |

`` /Script/TakesCore.TakeMetaData:SetTimecodeOut ``

## `` TakeMetaData:SetTimestamp ``

Задать временную метку этого дубля
@note: Доступно только для незаблокированных дублей

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTimestamp `` | `` FDateTime `` | — | — |

`` /Script/TakesCore.TakeMetaData:SetTimestamp ``

## `` TakeMetaData:Unlock ``

Разблокировать этот дубль, если он доступен только для чтения, что позволит снова его изменять

Результат — `` void ``.

Категория — Take.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakesCore.TakeMetaData:Unlock ``

## `` TakeRecorderSources:AddSource ``

Добавить новый источник в этот список источников шаблонного типа

@param InSourceType    Тип класса источника для добавления
@return Экземпляр указанного исходного типа

Результат — `` UTakeRecorderSource* ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSourceType `` | `` TSubclassOf<UTakeRecorderSource> `` | — | — |

`` /Script/TakesCore.TakeRecorderSources:AddSource ``

## `` TakeRecorderSources:GetSourcesCopy ``

Извлекает копию списка записываемых источников. Предназначено для схем, в которых невозможно
использовать TArrayView.
НЕ ИЗМЕНЯЙТЕ ЭТОТ МАССИВ, все изменения будут потеряны.

Результат — `` TArray<UTakeRecorderSource*> ``.

Категория — Take Recorder.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakesCore.TakeRecorderSources:GetSourcesCopy ``

## `` TakeRecorderSources:RemoveSource ``

Удалить указанный источник из этого списка

@param InSource        Подлежащий удалению источник

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSource `` | `` UTakeRecorderSource* `` | — | — |

`` /Script/TakesCore.TakeRecorderSources:RemoveSource ``

## `` TakeRecorderSources:StartRecordingSource ``

Вызывает потоки инициализации записи для каждого из указанных источников.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSources `` | `` TArray<UTakeRecorderSource*> `` | — | — |
| `` CurrentFrameTime `` | `` FQualifiedFrameTime `` | out, reference, const | — |

`` /Script/TakesCore.TakeRecorderSources:StartRecordingSource ``

## `` TakesCoreBlueprintLibrary:ComputeNextTakeNumber ``

Вычислить следующий неиспользованный номер последовательного дубля для указанного Slate

Результат — `` int32 ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Slate `` | `` FString `` | — | — |

`` /Script/TakesCore.TakesCoreBlueprintLibrary:ComputeNextTakeNumber ``

## `` TakesCoreBlueprintLibrary:FindTakes ``

Найти все существующие дубли, которые были записаны с указанным Slate

@param Slate        Slate, по которому необходимо выполнять фильтрацию
@param TakeNumber   Номер дубля, по которому необходимо выполнять фильтрацию. <=0 означает все дубли

Результат — `` TArray<FAssetData> ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Slate `` | `` FString `` | — | — |
| `` TakeNumber `` | `` int32 `` | — | `` 0 `` |

`` /Script/TakesCore.TakesCoreBlueprintLibrary:FindTakes ``

## `` TakesCoreBlueprintLibrary:OnTakeRecorderSlateChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Slate `` | `` FString `` | — | — |

`` /Script/TakesCore.TakesCoreBlueprintLibrary:OnTakeRecorderSlateChanged__DelegateSignature ``

## `` TakesCoreBlueprintLibrary:OnTakeRecorderTakeNumberChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TakeNumber `` | `` int32 `` | — | — |

`` /Script/TakesCore.TakesCoreBlueprintLibrary:OnTakeRecorderTakeNumberChanged__DelegateSignature ``

## `` TakesCoreBlueprintLibrary:SetOnTakeRecorderSlateChanged ``

Вызывается при изменении состояния.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OnTakeRecorderSlateChanged `` | `` FOnTakeRecorderSlateChanged `` | — | — |

`` /Script/TakesCore.TakesCoreBlueprintLibrary:SetOnTakeRecorderSlateChanged ``

## `` TakesCoreBlueprintLibrary:SetOnTakeRecorderTakeNumberChanged ``

Вызывается при изменении номера дубля.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OnTakeRecorderTakeNumberChanged `` | `` FOnTakeRecorderTakeNumberChanged `` | — | — |

`` /Script/TakesCore.TakesCoreBlueprintLibrary:SetOnTakeRecorderTakeNumberChanged ``

