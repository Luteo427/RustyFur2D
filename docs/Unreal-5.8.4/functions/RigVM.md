# RigVM

[Все модули](README.md)

## `` DataAssetLink:GetDataAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` TSoftObjectPtr<UDataAsset> ``.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.DataAssetLink:GetDataAsset ``

## `` DataAssetLink:SetDataAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDataAsset `` | `` TSoftObjectPtr<UDataAsset> `` | — | — |

`` /Script/RigVM.DataAssetLink:SetDataAsset ``

## `` RigVM:AddRigVMFunction ``

Добавить функцию для выполнения инструкций в эту виртуальную машину.
Инструкции выполнения могут затем ссылаться на функцию по индексу.

Результат — `` int32 ``.

Флаги — RequiredAPI, Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRigVMStruct `` | `` UScriptStruct* `` | — | — |
| `` InMethodName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVM.RigVM:AddRigVMFunction ``

## `` RigVM:Execute ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVM.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FRigVMExtendedExecuteContext `` | out | — |
| `` InEntryName `` | `` FName `` | out, reference, const | `` None `` |

`` /Script/RigVM.RigVM:Execute ``

## `` RigVM:GetParameterValueBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:GetParameterValueBool ``

## `` RigVM:GetParameterValueDouble ``

В метаданных движка назначение этой функции не описано.

Результат — `` double ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:GetParameterValueDouble ``

## `` RigVM:GetParameterValueFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:GetParameterValueFloat ``

## `` RigVM:GetParameterValueInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:GetParameterValueInt ``

## `` RigVM:GetParameterValueName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:GetParameterValueName ``

## `` RigVM:GetParameterValueQuat ``

В метаданных движка назначение этой функции не описано.

Результат — `` FQuat ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:GetParameterValueQuat ``

## `` RigVM:GetParameterValueString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:GetParameterValueString ``

## `` RigVM:GetParameterValueTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTransform ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:GetParameterValueTransform ``

## `` RigVM:GetParameterValueVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:GetParameterValueVector ``

## `` RigVM:GetParameterValueVector2D ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector2D ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:GetParameterValueVector2D ``

## `` RigVM:GetRigVMFunctionName ``

Возвращает название функции с учётом её индекса

Результат — `` FString ``.

Флаги — RequiredAPI, Native, Public, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionIndex `` | `` int32 `` | — | — |

`` /Script/RigVM.RigVM:GetRigVMFunctionName ``

## `` RigVM:GetStatistics ``

возвращает статистическую информацию

Результат — `` FRigVMStatistics ``.

Категория — RigVM.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVM:GetStatistics ``

## `` RigVM:SetParameterValueBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` bool `` | — | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:SetParameterValueBool ``

## `` RigVM:SetParameterValueDouble ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` double `` | — | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:SetParameterValueDouble ``

## `` RigVM:SetParameterValueFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` float `` | — | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:SetParameterValueFloat ``

## `` RigVM:SetParameterValueInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` int32 `` | — | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:SetParameterValueInt ``

## `` RigVM:SetParameterValueName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` FName `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:SetParameterValueName ``

## `` RigVM:SetParameterValueQuat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` FQuat `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:SetParameterValueQuat ``

## `` RigVM:SetParameterValueString ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` FString `` | — | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:SetParameterValueString ``

## `` RigVM:SetParameterValueTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` FTransform `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:SetParameterValueTransform ``

## `` RigVM:SetParameterValueVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` FVector `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:SetParameterValueVector ``

## `` RigVM:SetParameterValueVector2D ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` FVector2D `` | out, reference, const | — |
| `` InArrayIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/RigVM.RigVM:SetParameterValueVector2D ``

## `` RigVMHost:CanExecute ``

Допустимо для выполнения

Результат — `` bool ``.

Категория — RigVM.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMHost:CanExecute ``

## `` RigVMHost:Execute ``

Выполнить

Результат — `` bool ``.

Категория — RigVM.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEventName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVM.RigVMHost:Execute ``

## `` RigVMHost:ExecuteEvent ``

Выполнить определённое пользователем событие

Результат — `` bool ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEventName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVM.RigVMHost:ExecuteEvent ``

## `` RigVMHost:FindRigVMHosts ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMHost*> ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Outer `` | `` UObject* `` | — | — |
| `` OptionalClass `` | `` TSubclassOf<URigVMHost> `` | — | — |

`` /Script/RigVM.RigVMHost:FindRigVMHosts ``

## `` RigVMHost:GetAbsoluteTime ``

Получает текущее абсолютное время

Результат — `` float ``.

Категория — RigVM.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMHost:GetAbsoluteTime ``

## `` RigVMHost:GetCurrentFramesPerSecond ``

Возвращает текущее значение частоты кадров в секунду (со временем может измениться)

Результат — `` float ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMHost:GetCurrentFramesPerSecond ``

## `` RigVMHost:GetDeltaTime ``

Получить текущую дельту времени

Результат — `` float ``.

Категория — RigVM.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMHost:GetDeltaTime ``

## `` RigVMHost:GetExtendedExecuteContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMExtendedExecuteContext ``.

Категория — RigVM.

Флаги — Native, Public, BlueprintCallable.

`` /Script/RigVM.RigVMHost:GetExtendedExecuteContext ``

## `` RigVMHost:GetScriptAccessibleVariables ``

Возвращает названия переменных, которые доступны при написание сценариев

Результат — `` TArray<FName> ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMHost:GetScriptAccessibleVariables ``

## `` RigVMHost:GetSupportedEvents ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — RigVM.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMHost:GetSupportedEvents ``

## `` RigVMHost:GetVM ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVM* ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/RigVM.RigVMHost:GetVM ``

## `` RigVMHost:GetVariableAsString ``

Возвращает значение данной переменной в виде строки

Результат — `` FString ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVM.RigVMHost:GetVariableAsString ``

## `` RigVMHost:GetVariableType ``

Возвращает тип заданной переменной

Результат — `` FName ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVM.RigVMHost:GetVariableType ``

## `` RigVMHost:IsInitRequired ``

Возвращает true, если этот хост требует инициализации памяти ВМ

Результат — `` bool ``.

Категория — RigVM.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMHost:IsInitRequired ``

## `` RigVMHost:RemoveRunOnceEvent ``

Удаляет событие, выполняющееся один раз

Результат — `` bool ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEventName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVM.RigVMHost:RemoveRunOnceEvent ``

## `` RigVMHost:RequestInit ``

Запрашивает выполнение инициализации при очередном исполнении

Результат — `` void ``.

Категория — RigVM.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/RigVM.RigVMHost:RequestInit ``

## `` RigVMHost:RequestRunOnceEvent ``

Запрашивает запуск события один раз
@param InEventName Запускаемое событие
@param InEventIndex Устаревший аргумент. Не используется.

Результат — `` void ``.

Категория — RigVM.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEventName `` | `` FName `` | out, reference, const | — |
| `` InEventIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/RigVM.RigVMHost:RequestRunOnceEvent ``

## `` RigVMHost:SetAbsoluteAndDeltaTime ``

Задать текущее абсолютное время и дельту времени

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAbsoluteTime `` | `` float `` | — | — |
| `` InDeltaTime `` | `` float `` | — | — |

`` /Script/RigVM.RigVMHost:SetAbsoluteAndDeltaTime ``

## `` RigVMHost:SetAbsoluteTime ``

Задать текущее абсолютное время

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAbsoluteTime `` | `` float `` | — | — |
| `` InSetDeltaTimeZero `` | `` bool `` | — | `` false `` |

`` /Script/RigVM.RigVMHost:SetAbsoluteTime ``

## `` RigVMHost:SetDeltaTime ``

Задать текущую дельту времени

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDeltaTime `` | `` float `` | — | — |

`` /Script/RigVM.RigVMHost:SetDeltaTime ``

## `` RigVMHost:SetFramesPerSecond ``

Задать текущую частоту кадров

Результат — `` void ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFramesPerSecond `` | `` float `` | — | — |

`` /Script/RigVM.RigVMHost:SetFramesPerSecond ``

## `` RigVMHost:SetVariableFromString ``

Возвращает значение данной переменной в виде строки

Результат — `` bool ``.

Категория — RigVM.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` FString `` | — | — |

`` /Script/RigVM.RigVMHost:SetVariableFromString ``

## `` RigVMHost:SupportsEvent ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVM.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEventName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVM.RigVMHost:SupportsEvent ``

## `` RigVMPeformUserWorkflowDynamicDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOptions `` | `` URigVMUserWorkflowOptions* `` | const | — |
| `` InController `` | `` UObject* `` | — | — |

`` /Script/RigVM.RigVMPeformUserWorkflowDynamicDelegate__DelegateSignature ``

## `` RigVMProjectSettings:GetTag ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMTag ``.

Категория — Variants.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTagName `` | `` FName `` | — | — |

`` /Script/RigVM.RigVMProjectSettings:GetTag ``

## `` RigVMRuntimeAsset:BulkRemoveMemberVariables ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VM.

Флаги — RequiredAPI, Native, Protected, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/RigVM.RigVMRuntimeAsset:BulkRemoveMemberVariables ``

## `` RigVMRuntimeAsset:GetAssetVariables ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigVMGraphVariableDescription> ``.

Категория — VM.

Флаги — RequiredAPI, Native, Protected, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMRuntimeAsset:GetAssetVariables ``

## `` RigVMRuntimeAsset:GetEditorAsset ``

Это отражение для использования в Python; мы не можем добавить UFUNCTION в раздел WITH_EDITORONLY_DATA

Результат — `` UObject* ``.

Категория — VM.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVM.RigVMRuntimeAsset:GetEditorAsset ``

## `` RigVMRuntimeAsset:GetRigVMHostClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UClass* ``.

Категория — VM.

Флаги — Native, Protected, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMRuntimeAsset:GetRigVMHostClass ``

## `` RigVMRuntimeAsset:RemoveMemberVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VM.

Флаги — RequiredAPI, Native, Protected, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVM.RigVMRuntimeAsset:RemoveMemberVariable ``

## `` RigVMUserWorkflowOptions:IsValid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Options.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMUserWorkflowOptions:IsValid ``

## `` RigVMUserWorkflowOptions:ReportError ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Options.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMessage `` | `` FString `` | — | — |

`` /Script/RigVM.RigVMUserWorkflowOptions:ReportError ``

## `` RigVMUserWorkflowOptions:ReportInfo ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Options.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMessage `` | `` FString `` | — | — |

`` /Script/RigVM.RigVMUserWorkflowOptions:ReportInfo ``

## `` RigVMUserWorkflowOptions:ReportWarning ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Options.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMessage `` | `` FString `` | — | — |

`` /Script/RigVM.RigVMUserWorkflowOptions:ReportWarning ``

## `` RigVMUserWorkflowOptions:RequiresDialog ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Options.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVM.RigVMUserWorkflowOptions:RequiresDialog ``

