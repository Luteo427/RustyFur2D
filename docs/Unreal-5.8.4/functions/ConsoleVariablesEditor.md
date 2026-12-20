# ConsoleVariablesEditor

[Все модули](README.md)

## `` ConsoleVariablesEditorFunctionLibrary:AddValidatedCommandToCurrentPreset ``

Добавляет в текущую заготовку проверенную команду с её текущим значением.
Ресурс не сохраняется автоматически.
@return true, если успешно.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewCommand `` | `` FString `` | const | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:AddValidatedCommandToCurrentPreset ``

## `` ConsoleVariablesEditorFunctionLibrary:CopyCurrentListToAsset ``

Сохраняет в данный ресурс список консольных переменных, являющийся текущим в редакторе.
Ресурс не сохраняется автоматически.
@return true, если успешно.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAsset `` | `` UConsoleVariablesAsset* `` | — | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:CopyCurrentListToAsset ``

## `` ConsoleVariablesEditorFunctionLibrary:GetConsoleVariableSourceByName ``

Установить значение консольной переменной напрямую. Возвращает значение true, если консольный объект существует.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCommandName `` | `` FString `` | const | — |
| `` OutValue `` | `` FString `` | out | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:GetConsoleVariableSourceByName ``

## `` ConsoleVariablesEditorFunctionLibrary:GetConsoleVariableStringValue ``

Получить значение строки консольной переменной напрямую. Возвращает значение true, если консольный объект существует.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCommandName `` | `` FString `` | const | — |
| `` OutValue `` | `` FString `` | out | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:GetConsoleVariableStringValue ``

## `` ConsoleVariablesEditorFunctionLibrary:GetCurrentlyLoadedPreset ``

Возвращает текущий загруженный список переменных в редакторе переменных консоли.

Результат — `` UConsoleVariablesAsset* ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:GetCurrentlyLoadedPreset ``

## `` ConsoleVariablesEditorFunctionLibrary:GetEnableMultiUserCVarSync ``

Возвращает сведения о включении многопользовательской синхронизации для текущего экземпляра редактора.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:GetEnableMultiUserCVarSync ``

## `` ConsoleVariablesEditorFunctionLibrary:GetListOfCommandsFromPreset ``

Возвращает массив строк, содержащих имена команд для каждой команды, найденной в заданной заготовке.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAsset `` | `` UConsoleVariablesAsset* `` | const | — |
| `` OutCommandList `` | `` TArray<FString> `` | out | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:GetListOfCommandsFromPreset ``

## `` ConsoleVariablesEditorFunctionLibrary:LoadPresetIntoConsoleVariablesEditor ``

Загружает данный ресурс в редактор консольных переменных и задаёт все значения его переменной.

Результат — `` void ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAsset `` | `` UConsoleVariablesAsset* `` | const | — |
| `` InImportMode `` | `` EConsoleVariablesEditorPresetImportMode `` | const | `` AddToExisting `` |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:LoadPresetIntoConsoleVariablesEditor ``

## `` ConsoleVariablesEditorFunctionLibrary:RemoveCommandFromCurrentPreset ``

Удаляет команду из текущего набора настроек, если она присутствует в сохранённых данных.
Ресурс не сохраняется автоматически.
@return true, если успешно.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewCommand `` | `` FString `` | const | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:RemoveCommandFromCurrentPreset ``

## `` ConsoleVariablesEditorFunctionLibrary:SetConsoleVariableByName_Bool ``

Установить значение консольной переменной напрямую. Возвращает значение true, если консольный объект существует.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCommandName `` | `` FString `` | const | — |
| `` InValue `` | `` bool `` | const | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:SetConsoleVariableByName_Bool ``

## `` ConsoleVariablesEditorFunctionLibrary:SetConsoleVariableByName_Float ``

Установить значение консольной переменной напрямую. Возвращает значение true, если консольный объект существует.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCommandName `` | `` FString `` | const | — |
| `` InValue `` | `` float `` | const | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:SetConsoleVariableByName_Float ``

## `` ConsoleVariablesEditorFunctionLibrary:SetConsoleVariableByName_Int ``

Установить значение консольной переменной напрямую. Возвращает значение true, если консольный объект существует.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCommandName `` | `` FString `` | const | — |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:SetConsoleVariableByName_Int ``

## `` ConsoleVariablesEditorFunctionLibrary:SetConsoleVariableByName_String ``

Установить значение консольной переменной напрямую. Возвращает значение true, если консольный объект существует.

Результат — `` bool ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCommandName `` | `` FString `` | const | — |
| `` InValue `` | `` FString `` | const | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:SetConsoleVariableByName_String ``

## `` ConsoleVariablesEditorFunctionLibrary:SetEnableMultiUserCVarSync ``

Включить или отключить настройку синхронизации многопользовательского режима для текущего экземпляра редактора.

Результат — `` void ``.

Категория — Console Variables Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bNewSetting `` | `` bool `` | — | — |

`` /Script/ConsoleVariablesEditor.ConsoleVariablesEditorFunctionLibrary:SetEnableMultiUserCVarSync ``

