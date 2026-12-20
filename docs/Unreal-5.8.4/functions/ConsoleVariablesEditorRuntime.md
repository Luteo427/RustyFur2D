# ConsoleVariablesEditorRuntime

[Все модули](README.md)

## `` ConsoleVariablesAsset:AddFrom ``

Добавить список переменных из входящего ресурса в этот список ресурсов

Результат — `` void ``.

Категория — Console Variables Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetToCopy `` | `` UConsoleVariablesAsset* `` | const | — |

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:AddFrom ``

## `` ConsoleVariablesAsset:AddOrSetConsoleObjectSavedData ``

Задать значение сохранённой консольной переменной при совпадении названия. Если совпадение не будет найдено, добавить в список новую консольную переменную.

Результат — `` void ``.

Категория — Console Variables Asset.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InData `` | `` FConsoleVariablesEditorAssetSaveData `` | out, reference, const | — |

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:AddOrSetConsoleObjectSavedData ``

## `` ConsoleVariablesAsset:CopyFrom ``

Копировать список переменных из входного ресурса в этот ресурс

Результат — `` void ``.

Категория — Console Variables Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetToCopy `` | `` UConsoleVariablesAsset* `` | const | — |

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:CopyFrom ``

## `` ConsoleVariablesAsset:ExecuteSavedCommands ``

Исполняет все команды, сохранённые в этом ресурсе, с возможностью исполнения только отмеченных в интерфейсе.
@param bOnlyIncludeChecked Если установить значение "true", будут охвачены только команды и переменные, отмеченные в интерфейсе редактора консольных переменных. Иначе будут охвачены все.

Результат — `` void ``.

Категория — Console Variables Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` bOnlyIncludeChecked `` | `` bool `` | — | `` false `` |

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:ExecuteSavedCommands ``

## `` ConsoleVariablesAsset:FindSavedDataByCommandString ``

Выводит FConsoleVariablesEditorAssetSaveData, совпадающие с InCommand. Возвращает сведения о нахождении совпадения. Обладает чувствительностью к регистру.

Результат — `` bool ``.

Категория — Console Variables Asset.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCommandString `` | `` FString `` | — | — |
| `` OutValue `` | `` FConsoleVariablesEditorAssetSaveData `` | out | — |
| `` SearchCase `` | `` TEnumAsByte<ESearchCase::Type> `` | const | `` IgnoreCase `` |

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:FindSavedDataByCommandString ``

## `` ConsoleVariablesAsset:GetSavedCommands ``

Возвращает информацию из сохранённого списка консольных переменных: название переменной, её тип и значение на момент сохранения ресурса.

Результат — `` TArray<FConsoleVariablesEditorAssetSaveData> ``.

Категория — Console Variables Asset.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:GetSavedCommands ``

## `` ConsoleVariablesAsset:GetSavedCommandsAsCommaSeparatedString ``

Возвращает сохранённый список консольных переменных в виде строки значений, разделённых запятой. Функция полезна для передачи команд и переменных в командную строку.
@param bOnlyIncludeChecked Если true, будут включены только команды и переменные, отмеченные в интерфейсе редактора консольных переменных. В противном случае будет включено все.

Результат — `` FString ``.

Категория — Console Variables Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bOnlyIncludeChecked `` | `` bool `` | — | `` false `` |

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:GetSavedCommandsAsCommaSeparatedString ``

## `` ConsoleVariablesAsset:GetSavedCommandsAsStringArray ``

Возвращает сохранённый список консольных переменных в виде массива FString.
@param bOnlyIncludeChecked Если true, будут включены только команды и переменные, отмеченные в интерфейсе редактора консольных переменных. В противном случае будет включено все.

Результат — `` TArray<FString> ``.

Категория — Console Variables Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bOnlyIncludeChecked `` | `` bool `` | — | `` false `` |

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:GetSavedCommandsAsStringArray ``

## `` ConsoleVariablesAsset:GetSavedCommandsCount ``

Возвращает сведения о количестве сериализированых консольных переменных в этом ресурсе

Результат — `` int32 ``.

Категория — Console Variables Asset.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:GetSavedCommandsCount ``

## `` ConsoleVariablesAsset:GetVariableCollectionDescription ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — Console Variables Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:GetVariableCollectionDescription ``

## `` ConsoleVariablesAsset:RemoveConsoleVariable ``

Возвращает true, если элемент был обнаружен и успешно удалён.

Результат — `` bool ``.

Категория — Console Variables Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCommandString `` | `` FString `` | — | — |

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:RemoveConsoleVariable ``

## `` ConsoleVariablesAsset:ReplaceSavedCommands ``

Полностью заменяет сохранённые данные новыми

Результат — `` void ``.

Категория — Console Variables Asset.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Replacement `` | `` TArray<FConsoleVariablesEditorAssetSaveData> `` | out, reference, const | — |

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:ReplaceSavedCommands ``

## `` ConsoleVariablesAsset:SetVariableCollectionDescription ``

Задаёт описание данной коллекции переменных.

Результат — `` void ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableCollectionDescription `` | `` FString `` | — | — |

`` /Script/ConsoleVariablesEditorRuntime.ConsoleVariablesAsset:SetVariableCollectionDescription ``

