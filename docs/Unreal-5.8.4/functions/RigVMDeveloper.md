# RigVMDeveloper

[Все модули](README.md)

## `` RigVMActionStack:CancelUndoBracket ``

Отменяет скобку/область отмены действия.
Это в первую очередь удобно для Python.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InController `` | `` URigVMController* `` | — | — |

`` /Script/RigVMDeveloper.RigVMActionStack:CancelUndoBracket ``

## `` RigVMActionStack:CloseUndoBracket ``

Закрывает скобку/область отмены действия.
Это в первую очередь удобно для Python.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InController `` | `` URigVMController* `` | — | — |

`` /Script/RigVMDeveloper.RigVMActionStack:CloseUndoBracket ``

## `` RigVMActionStack:OpenUndoBracket ``

Открывает скобку/область отмены для записи действий.
Это в первую очередь удобно для Python.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InController `` | `` URigVMController* `` | — | — |
| `` InTitle `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMActionStack:OpenUndoBracket ``

## `` RigVMActionStack:Redo ``

Извлекает последнее действие из стека повторов и выполняет для него повтор.
Примечание: на самом деле это следует использовать только для тестов элементов, вместо этого
используйте основной метод повтора действия в GEditor.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InController `` | `` URigVMController* `` | — | — |

`` /Script/RigVMDeveloper.RigVMActionStack:Redo ``

## `` RigVMActionStack:Undo ``

Извлекает последнее действие из стека отмен и выполняет для него отмену.
Примечание: на самом деле это следует использовать только для тестов элементов, вместо этого
используйте основной метод отмены действия в GEditor.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InController `` | `` URigVMController* `` | — | — |

`` /Script/RigVMDeveloper.RigVMActionStack:Undo ``

## `` RigVMArrayNode:GetCPPType ``

Возвращает тип данных C++ элемента

Результат — `` FString ``.

Категория — RigVMArrayNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMArrayNode:GetCPPType ``

## `` RigVMArrayNode:GetCPPTypeObject ``

Возвращает структуру типа данных C++ массива (или nullptr)

Результат — `` UObject* ``.

Категория — RigVMArrayNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMArrayNode:GetCPPTypeObject ``

## `` RigVMArrayNode:GetOpCode ``

Возвращает код операции этого узла

Результат — `` ERigVMOpCode ``.

Категория — RigVMArrayNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMArrayNode:GetOpCode ``

## `` RigVMBlueprint:AddMemberVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — Variables.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` bIsPublic `` | `` bool `` | — | `` false `` |
| `` bIsReadOnly `` | `` bool `` | — | `` false `` |
| `` InDefaultValue `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMBlueprint:AddMemberVariable ``

## `` RigVMBlueprint:AddModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMGraph* ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FString `` | — | `` Rig Graph `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMBlueprint:AddModel ``

## `` RigVMBlueprint:BulkRemoveMemberVariables ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Variables.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBlueprint:BulkRemoveMemberVariables ``

## `` RigVMBlueprint:ChangeMemberVariableType ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Variables.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` bIsPublic `` | `` bool `` | — | `` false `` |
| `` bIsReadOnly `` | `` bool `` | — | `` false `` |
| `` InDefaultValue `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMBlueprint:ChangeMemberVariableType ``

## `` RigVMBlueprint:CreateRigVMHost ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMHost* ``.

Категория — VM.

Флаги — Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMBlueprint:CreateRigVMHost ``

## `` RigVMBlueprint:GeneratePythonCommands ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMBlueprint:GeneratePythonCommands ``

## `` RigVMBlueprint:GetAllModels ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMGraph*> ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetAllModels ``

## `` RigVMBlueprint:GetAssetVariantBP ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMVariant ``.

Категория — Variants.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetAssetVariantBP ``

## `` RigVMBlueprint:GetAssetVariantRef ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMVariantRef ``.

Категория — Variants.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetAssetVariantRef ``

## `` RigVMBlueprint:GetAutoVMRecompile ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetAutoVMRecompile ``

## `` RigVMBlueprint:GetAvailableRigVMStructs ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UStruct*> ``.

Категория — VM.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetAvailableRigVMStructs ``

## `` RigVMBlueprint:GetController ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMController* ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraph `` | `` URigVMGraph* `` | const | `` None `` |

`` /Script/RigVMDeveloper.RigVMBlueprint:GetController ``

## `` RigVMBlueprint:GetControllerByName ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMController* ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraphName `` | `` FString `` | const | — |

`` /Script/RigVMDeveloper.RigVMBlueprint:GetControllerByName ``

## `` RigVMBlueprint:GetDebuggedRigVMHost ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMHost* ``.

Категория — VM.

Флаги — Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetDebuggedRigVMHost ``

## `` RigVMBlueprint:GetDefaultModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMGraph* ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetDefaultModel ``

## `` RigVMBlueprint:GetFocusedModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMGraph* ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetFocusedModel ``

## `` RigVMBlueprint:GetLocalFunctionLibrary ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMFunctionLibrary* ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetLocalFunctionLibrary ``

## `` RigVMBlueprint:GetMatchingVariants ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigVMVariantRef> ``.

Категория — Variants.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetMatchingVariants ``

## `` RigVMBlueprint:GetMemberVariables ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigVMGraphVariableDescription> ``.

Категория — Variables.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetMemberVariables ``

## `` RigVMBlueprint:GetModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMGraph* ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEdGraph `` | `` UEdGraph* `` | const | `` None `` |

`` /Script/RigVMDeveloper.RigVMBlueprint:GetModel ``

## `` RigVMBlueprint:GetOrCreateController ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMController* ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraph `` | `` URigVMGraph* `` | — | `` None `` |

`` /Script/RigVMDeveloper.RigVMBlueprint:GetOrCreateController ``

## `` RigVMBlueprint:GetOrCreateLocalFunctionLibrary ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMFunctionLibrary* ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMBlueprint:GetOrCreateLocalFunctionLibrary ``

## `` RigVMBlueprint:GetRigVMHostClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UClass* ``.

Категория — VM.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMBlueprint:GetRigVMHostClass ``

## `` RigVMBlueprint:JoinAssetVariant ``

Объединяет ГУИД ресурса с предоставленным для присоединения к набору вариантов

Результат — `` bool ``.

Категория — Variants.

Флаги — Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBlueprint:JoinAssetVariant ``

## `` RigVMBlueprint:RecompileVM ``

--- Конец интерфейса IRigVMClientHost ---

Результат — `` void ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMBlueprint:RecompileVM ``

## `` RigVMBlueprint:RecompileVMIfRequired ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMBlueprint:RecompileVMIfRequired ``

## `` RigVMBlueprint:RemoveMemberVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Variables.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBlueprint:RemoveMemberVariable ``

## `` RigVMBlueprint:RemoveModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FString `` | — | `` Rig Graph `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMBlueprint:RemoveModel ``

## `` RigVMBlueprint:RenameMemberVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Variables.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldName `` | `` FName `` | out, reference, const | — |
| `` InNewName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBlueprint:RenameMemberVariable ``

## `` RigVMBlueprint:RequestAutoVMRecompilation ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMBlueprint:RequestAutoVMRecompilation ``

## `` RigVMBlueprint:RequestRigVMInit ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMBlueprint:RequestRigVMInit ``

## `` RigVMBlueprint:SetAutoVMRecompile ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Blueprint.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bAutoRecompile `` | `` bool `` | — | — |

`` /Script/RigVMDeveloper.RigVMBlueprint:SetAutoVMRecompile ``

## `` RigVMBlueprint:SetVariableIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Variables.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |
| `` NewIndex `` | `` int32 `` | — | — |

`` /Script/RigVMDeveloper.RigVMBlueprint:SetVariableIndex ``

## `` RigVMBlueprint:SplitAssetVariant ``

Сбрасывает значение ГУИД ресурса на новое и отделяет его от прежнего набора вариантов

Результат — `` bool ``.

Категория — Variants.

Флаги — Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMBlueprint:SplitAssetVariant ``

## `` RigVMBlueprint:SuspendNotifications ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Blueprint.

Флаги — Final, Native, Private, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSuspendNotifs `` | `` bool `` | — | — |

`` /Script/RigVMDeveloper.RigVMBlueprint:SuspendNotifications ``

## `` RigVMBuildData:CreateAssetVariant ``

Создаёт новый вариант ресурса

Результат — `` FRigVMVariantRef ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |
| `` InName `` | `` FName `` | — | `` None `` |

`` /Script/RigVMDeveloper.RigVMBuildData:CreateAssetVariant ``

## `` RigVMBuildData:CreateFunctionVariant ``

Создаёт новый вариант функции графа в рамках одного ресурса

Результат — `` FRigVMVariantRef ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionIdentifier `` | `` FRigVMGraphFunctionIdentifier `` | out, reference, const | — |
| `` InName `` | `` FName `` | — | `` None `` |

`` /Script/RigVMDeveloper.RigVMBuildData:CreateFunctionVariant ``

## `` RigVMBuildData:FindAssetVariantRefs ``

Найдёт все варианты ресурса, соответствующие указанному ГУИД

Результат — `` TArray<FRigVMVariantRef> ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBuildData:FindAssetVariantRefs ``

## `` RigVMBuildData:FindFunctionVariantRefs ``

Найдёт все варианты функции, соответствующие указанному ГУИД

Результат — `` TArray<FRigVMVariantRef> ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBuildData:FindFunctionVariantRefs ``

## `` RigVMBuildData:GatherAllAssetVariantRefs ``

Найдёт все ссылки на варианты ресурсов

Результат — `` TArray<FRigVMVariantRef> ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMBuildData:GatherAllAssetVariantRefs ``

## `` RigVMBuildData:GatherAllFunctionVariantRefs ``

Найдёт все ссылки на публичные варианты функций, а также ссылки на частные варианты функций из загруженных ресурсов

Результат — `` TArray<FRigVMVariantRef> ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMBuildData:GatherAllFunctionVariantRefs ``

## `` RigVMBuildData:GatherFunctionVariantRefsForAsset ``

Найдёт ссылки на публичные варианты функций внутри этого ресурса, а также ссылки на частные варианты функций, если ресурс загружен

Результат — `` TArray<FRigVMVariantRef> ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBuildData:GatherFunctionVariantRefsForAsset ``

## `` RigVMBuildData:Get ``

Возвращает единственный экземпляр данных построения

Результат — `` URigVMBuildData* ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/RigVMDeveloper.RigVMBuildData:Get ``

## `` RigVMBuildData:GetAllFunctionIdentifiers ``

Возвращает все известные идентификаторы публичных функций, используемых в проекте

Результат — `` TArray<FRigVMGraphFunctionIdentifier> ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bOnlyPublic `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMBuildData:GetAllFunctionIdentifiers ``

## `` RigVMBuildData:GetAssetDataForPath ``

Возвращает данные ресурса по заданному пути объекта

Результат — `` FAssetData ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObjectPath `` | `` FSoftObjectPath `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBuildData:GetAssetDataForPath ``

## `` RigVMBuildData:GetAssetDataForVariant ``

Возвращает данные о ресурсе по ссылке на вариант

Результат — `` FAssetData ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariantRef `` | `` FRigVMVariantRef `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBuildData:GetAssetDataForVariant ``

## `` RigVMBuildData:GetFunctionIdentifierForVariant ``

Возвращает идентификатор функции по ссылке на вариант

Результат — `` FRigVMGraphFunctionIdentifier ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariantRef `` | `` FRigVMVariantRef `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBuildData:GetFunctionIdentifierForVariant ``

## `` RigVMBuildData:GetUsedFunctionIdentifiers ``

Возвращает все известные идентификаторы публичных функций, используемых в проекте

Результат — `` TArray<FRigVMGraphFunctionIdentifier> ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bOnlyPublic `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMBuildData:GetUsedFunctionIdentifiers ``

## `` RigVMBuildData:GetVariantRefForAsset ``

Возвращает данные о ресурсе по ссылке на вариант

Результат — `` FRigVMVariantRef ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBuildData:GetVariantRefForAsset ``

## `` RigVMBuildData:JoinVariantSet ``

Объединяет вариант с набором другого варианта

Результат — `` FRigVMVariantRef ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariantRef `` | `` FRigVMVariantRef `` | out, reference, const | — |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBuildData:JoinVariantSet ``

## `` RigVMBuildData:SplitVariantFromSet ``

Выделяет вариант из набора вариантов (путём назначения нового уникального ГУИД)

Результат — `` FRigVMVariantRef ``.

Категория — RigVMBuildData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariantRef `` | `` FRigVMVariantRef `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMBuildData:SplitVariantFromSet ``

## `` RigVMCommentNode:GetCommentBubbleVisible ``

Возвращает текущую видимость выноски для этого комментария, добавленную пользователем.

Результат — `` bool ``.

Категория — RigVMCommentNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMCommentNode:GetCommentBubbleVisible ``

## `` RigVMCommentNode:GetCommentColorBubble ``

Возвращает текущее наследование цвета выноски для этого комментария, добавленное пользователем.

Результат — `` bool ``.

Категория — RigVMCommentNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMCommentNode:GetCommentColorBubble ``

## `` RigVMCommentNode:GetCommentFontSize ``

Возвращает текущий размер шрифта для этого комментария, добавленный пользователем.

Результат — `` int32 ``.

Категория — RigVMCommentNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMCommentNode:GetCommentFontSize ``

## `` RigVMCommentNode:GetCommentText ``

Возвращает текущий текст этого комментария, добавленный пользователем.

Результат — `` FString ``.

Категория — RigVMCommentNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMCommentNode:GetCommentText ``

## `` RigVMCompiler:Compile ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — FRigVMCompiler.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraphs `` | `` TArray<URigVMGraph*> `` | — | — |
| `` InController `` | `` URigVMController* `` | — | — |
| `` OutVM `` | `` URigVM* `` | — | — |

`` /Script/RigVMDeveloper.RigVMCompiler:Compile ``

## `` RigVMCompiler:CompileVM ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — FRigVMCompiler.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraphs `` | `` TArray<URigVMGraph*> `` | — | — |
| `` InController `` | `` URigVMController* `` | — | — |
| `` OutVM `` | `` URigVM* `` | — | — |
| `` Context `` | `` FRigVMExtendedExecuteContext `` | out | — |

`` /Script/RigVMDeveloper.RigVMCompiler:CompileVM ``

## `` RigVMController:AddAggregatePin ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FString `` | — | — |
| `` InPinName `` | `` FString `` | — | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddAggregatePin ``

## `` RigVMController:AddArrayNode ``

Добавляет узел массива к отредактированному графу.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOpCode `` | `` ERigVMOpCode `` | — | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObject `` | `` UObject* `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bIsPatching `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddArrayNode ``

## `` RigVMController:AddArrayNodeFromObjectPath ``

Добавляет узел массива к отредактированному графу с учётом пути объекта структуры.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOpCode `` | `` ERigVMOpCode `` | — | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FString `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bIsPatching `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddArrayNodeFromObjectPath ``

## `` RigVMController:AddArrayPin ``

Добавляет контакт элемента массива в конец контакта массива.
Это приводит к возникновению изменённого события PinArraySizeChanged.

Результат — `` FString ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InArrayPinPath `` | `` FString `` | — | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddArrayPin ``

## `` RigVMController:AddBranchNode ``

Добавляет узел ветки в граф.
Узлы веток можно использовать для разделения выполнения на несколько ветвей,
что позволяет управлять поведением с помощью логики.

Результат — `` URigVMNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddBranchNode ``

## `` RigVMController:AddCommentNode ``

Добавляет узел комментария к отредактированном графе.
Комментарии могут использоваться как аннотации для графа.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMCommentNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCommentText `` | `` FString `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InSize `` | `` FVector2D `` | out, reference, const | `` (X=400.000,Y=300.000) `` |
| `` InColor `` | `` FLinearColor `` | out, reference, const | `` (R=0.000000,G=0.000000,B=0.000000,A=1.000000) `` |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddCommentNode ``

## `` RigVMController:AddDefaultTagToFunctionVariant ``

Добавляет тег по умолчанию к варианту функции

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` InTagName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddDefaultTagToFunctionVariant ``

## `` RigVMController:AddEmptyPinCategory ``

Добавляет новую категорию контактов. Эта категория актуальна только для пользовательского интерфейса и используется
для упорядочивания контактов в пользовательском интерфейсе узла и на панели сведений.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InCategory `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddEmptyPinCategory ``

## `` RigVMController:AddEnumNode ``

Добавляет узел перечисления в граф
Узлы перечисления можно использовать для представления постоянных значений перечисления в пределах графа

Результат — `` URigVMEnumNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCPPTypeObjectPath `` | `` FName `` | out, reference, const | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddEnumNode ``

## `` RigVMController:AddExposedPin ``

Добавляет предоставленный контакт в граф, контролируемый этим параметром

Результат — `` FName ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinName `` | `` FName `` | out, reference, const | — |
| `` InDirection `` | `` ERigVMPinDirection `` | — | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FName `` | out, reference, const | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bIsInputVariable `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddExposedPin ``

## `` RigVMController:AddExternalFunctionReferenceNode ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMFunctionReferenceNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InHostPath `` | `` FString `` | — | — |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` InNodePosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddExternalFunctionReferenceNode ``

## `` RigVMController:AddFreeRerouteNode ``

Добавляет свободный узел переадресации

Результат — `` URigVMRerouteNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FName `` | out, reference, const | — |
| `` bIsConstant `` | `` bool `` | — | — |
| `` InCustomWidgetName `` | `` FName `` | out, reference, const | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:AddFreeRerouteNode ``

## `` RigVMController:AddFunctionReferenceNode ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMFunctionReferenceNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionDefinition `` | `` URigVMLibraryNode* `` | — | — |
| `` InNodePosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddFunctionReferenceNode ``

## `` RigVMController:AddFunctionReferenceNodeFromDescription ``

Добавляет в граф ссылку на функцию / выполнение функции

Результат — `` URigVMFunctionReferenceNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionDefinition `` | `` FRigVMGraphFunctionHeader `` | out, reference, const | — |
| `` InNodePosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddFunctionReferenceNodeFromDescription ``

## `` RigVMController:AddFunctionToLibrary ``

Добавляет определение функции в граф библиотеки функций

Результат — `` URigVMLibraryNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` bMutable `` | `` bool `` | — | — |
| `` InNodePosition `` | `` FVector2D `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddFunctionToLibrary ``

## `` RigVMController:AddIfNode ``

Добавляет узел "если" в блок-схему.
Узлы "если" можно использовать для выбора между двумя значениями на основе условия.

Результат — `` URigVMNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FName `` | out, reference, const | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddIfNode ``

## `` RigVMController:AddIfNodeFromStruct ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InScriptStruct `` | `` UScriptStruct* `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:AddIfNodeFromStruct ``

## `` RigVMController:AddInjectedNode ``

Добавляет к отредактированном графе функцию / узел структуры в качестве внедрённого узла.
UnitNode представляет декларацию RIGVM_METHOD для USTRUCT.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMInjectionInfo* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bAsInput `` | `` bool `` | — | — |
| `` InScriptStruct `` | `` UScriptStruct* `` | — | — |
| `` InMethodName `` | `` FName `` | out, reference, const | — |
| `` InInputPinName `` | `` FName `` | out, reference, const | — |
| `` InOutputPinName `` | `` FName `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddInjectedNode ``

## `` RigVMController:AddInjectedNodeFromStructPath ``

Добавляет к отредактированном графе функцию / узел структуры в качестве внедрённого узла.
UnitNode представляет декларацию RIGVM_METHOD для USTRUCT.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMInjectionInfo* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bAsInput `` | `` bool `` | — | — |
| `` InScriptStructPath `` | `` FString `` | — | — |
| `` InMethodName `` | `` FName `` | out, reference, const | — |
| `` InInputPinName `` | `` FName `` | out, reference, const | — |
| `` InOutputPinName `` | `` FName `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:AddInjectedNodeFromStructPath ``

## `` RigVMController:AddInvokeEntryNode ``

Добавляет узел вызова записи
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMInvokeEntryNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEntryName `` | `` FName `` | out, reference, const | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddInvokeEntryNode ``

## `` RigVMController:AddLink ``

Добавляет связь в граф.
Это приводит к возникновению изменённого события LinkAdded.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOutputPinPath `` | `` FString `` | — | — |
| `` InInputPinPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` InUserDirection `` | `` ERigVMPinDirection `` | — | `` Output `` |
| `` bCreateCastNode `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddLink ``

## `` RigVMController:AddLocalVariable ``

Добавить локальную переменную в граф

Результат — `` FRigVMGraphVariableDescription ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObject `` | `` UObject* `` | — | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddLocalVariable ``

## `` RigVMController:AddLocalVariableFromObjectPath ``

Добавить локальную переменную в граф с учётом пути объекта структуры.

Результат — `` FRigVMGraphVariableDescription ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FString `` | — | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:AddLocalVariableFromObjectPath ``

## `` RigVMController:AddOverrideToAllPinsOnNode ``

Добавляет переопределение ко всем контактам узла

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddOverrideToAllPinsOnNode ``

## `` RigVMController:AddOverrideToAllPinsOnNodes ``

Добавляет переопределение ко всем контактам в списке узлов

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddOverrideToAllPinsOnNodes ``

## `` RigVMController:AddOverrideToPin ``

Добавляет переопределение к данному пути контакта

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddOverrideToPin ``

## `` RigVMController:AddOverrideToPins ``

Добавляет переопределение к данному списку путей контактов

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPaths `` | `` TArray<FString> `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddOverrideToPins ``

## `` RigVMController:AddParameterNode ``

Добавляет узел параметра к отредактированном графе.
Параметры представляют аргументы ввода или вывода для графа / функции.
Параметры ввода являются постоянными значениями / литералами.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMParameterNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObject `` | `` UObject* `` | — | — |
| `` bIsInput `` | `` bool `` | — | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddParameterNode ``

## `` RigVMController:AddParameterNodeFromObjectPath ``

Добавляет узел параметра к отредактированном графе с учётом пути объекта структуры.
Параметры представляют аргументы ввода или вывода для графа / функции.
Параметры ввода являются постоянными значениями / литералами.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMParameterNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FString `` | — | — |
| `` bIsInput `` | `` bool `` | — | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddParameterNodeFromObjectPath ``

## `` RigVMController:AddRerouteNodeOnLink ``

Добавляет узел переадресации в существующей ссылке к отредактированному графу.
Узлы переадресации можно использовать для визуального улучшения потока данных,
однако для них не требуется дополнительной памяти и они носят чисто
косметический характер. Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMRerouteNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLink `` | `` URigVMLink* `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddRerouteNodeOnLink ``

## `` RigVMController:AddRerouteNodeOnLinkPath ``

Добавляет узел переадресации в существующей ссылке к отредактированному графу с учётом строкового представления ссылки.
Узлы переадресации можно использовать для визуального улучшения потока данных,
однако для них не требуется дополнительной памяти и они носят чисто
косметический характер. Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMRerouteNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLinkPinPathRepresentation `` | `` FString `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddRerouteNodeOnLinkPath ``

## `` RigVMController:AddRerouteNodeOnPin ``

Добавляет узел переадресации в существующем контакте к отредактированному графу редактора.
Узлы переадресации можно использовать для визуального улучшения потока данных,
однако для них не требуется дополнительной памяти и они носят чисто
косметический характер. Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMRerouteNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bAsInput `` | `` bool `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddRerouteNodeOnPin ``

## `` RigVMController:AddSelectNode ``

Добавляет новый блок выбора в граф.
Узлы выбора можно использовать для выбора между несколькими значениями на основе индекса.

Результат — `` URigVMNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FName `` | out, reference, const | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddSelectNode ``

## `` RigVMController:AddSelectNodeFromStruct ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InScriptStruct `` | `` UScriptStruct* `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:AddSelectNodeFromStruct ``

## `` RigVMController:AddTagToFunctionVariant ``

Добавляет тег к варианту функции

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` InTag `` | `` FRigVMTag `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddTagToFunctionVariant ``

## `` RigVMController:AddTemplateNode ``

Добавляет узел шаблона в блок-схему.

Результат — `` URigVMTemplateNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNotation `` | `` FName `` | out, reference, const | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddTemplateNode ``

## `` RigVMController:AddTrait ``

Добавляет типаж в узел

Результат — `` FName ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InTraitTypeObjectPath `` | `` FName `` | out, reference, const | — |
| `` InTraitName `` | `` FName `` | out, reference, const | `` None `` |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` InPinIndex `` | `` int32 `` | — | `` -1 `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddTrait ``

## `` RigVMController:AddUnitNode ``

Добавляет узел функции/структуры к отредактированному графу.
UnitNode представляет декларацию RIGVM_METHOD в USTRUCT.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMUnitNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InScriptStruct `` | `` UScriptStruct* `` | — | — |
| `` InMethodName `` | `` FName `` | out, reference, const | `` Execute `` |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddUnitNode ``

## `` RigVMController:AddUnitNodeFromStructPath ``

Добавляет функцию / узел структуры к отредактированном графе с учётом пути объекта структуры.
UnitNode представляет декларацию RIGVM_METHOD в USTRUCT.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMUnitNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InScriptStructPath `` | `` FString `` | — | — |
| `` InMethodName `` | `` FName `` | out, reference, const | `` Execute `` |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddUnitNodeFromStructPath ``

## `` RigVMController:AddUnitNodeWithDefaults ``

Добавляет функцию / узел структуры к отредактированному графу.
UnitNode представляет декларацию RIGVM_METHOD в USTRUCT.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMUnitNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InScriptStruct `` | `` UScriptStruct* `` | — | — |
| `` InDefaults `` | `` FString `` | — | — |
| `` InMethodName `` | `` FName `` | out, reference, const | `` Execute `` |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddUnitNodeWithDefaults ``

## `` RigVMController:AddVariableNode ``

Добавляет узел переменной в отредактированную блок-схему.
Переменные представляют локальное рабочее состояние функции и
доступны для чтения и записи.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMVariableNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObject `` | `` UObject* `` | — | — |
| `` bIsGetter `` | `` bool `` | — | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddVariableNode ``

## `` RigVMController:AddVariableNodeFromObjectPath ``

Добавляет узел переменной к отредактированной блок-схеме с учётом пути к объекту структуры.
Переменные представляют локальное рабочее состояние функции и
доступны для чтения (bIsGetter == true) или записи (bIsGetter == false).
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` URigVMVariableNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FString `` | — | — |
| `` bIsGetter `` | `` bool `` | — | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` InNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:AddVariableNodeFromObjectPath ``

## `` RigVMController:BindPinToVariable ``

Привязывает контакт к переменной (или удаляет привязку с учётом NAME_None)
Это приводит к возникновению изменённого события PinBoundVariableChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` InNewBoundVariablePath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:BindPinToVariable ``

## `` RigVMController:BreakAllLinks ``

Удаляет все ссылки на указанный контакт из графа.
Может привести к возникновению множественного изменённого события LinkRemoved.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bAsInput `` | `` bool `` | — | `` true `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:BreakAllLinks ``

## `` RigVMController:BreakLink ``

Удаляет связь из графа.
Это приводит к возникновению изменённого события LinkRemoved.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOutputPinPath `` | `` FString `` | — | — |
| `` InInputPinPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:BreakLink ``

## `` RigVMController:CanImportNodesFromText ``

Экспортирует указанные узлы в виде текста

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InText `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:CanImportNodesFromText ``

## `` RigVMController:CancelUndoBracket ``

Отменяет скобку/транзакцию в пределах области отмены действия.
Это в первую очередь удобно для Python.
Это приводит к возникновению изменённого события UndoBracketCanceled.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMController:CancelUndoBracket ``

## `` RigVMController:ChangeExposedPinType ``

Изменяет тип предоставленного контакта на графе, контролируемом этим параметром

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | out, reference | — |
| `` bSetupOrphanPins `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ChangeExposedPinType ``

## `` RigVMController:ClearArrayPin ``

Удаляет все (кроме одного) контакты элементов массива из контакта массива.
Это приводит к возникновению изменённого события PinArraySizeChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InArrayPinPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ClearArrayPin ``

## `` RigVMController:ClearNodeLayout ``

Удаляет любую информацию о компоновке из узла

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ClearNodeLayout ``

## `` RigVMController:ClearNodeSelection ``

Отменяет выбор всех текущих выделенных узлов в графе.
Это может привести к возникновению нескольких изменённых событий NodeDeselected.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ClearNodeSelection ``

## `` RigVMController:ClearOverrideOnAllPinsOnNode ``

Очищает переопределения для всех контактов в узле

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ClearOverrideOnAllPinsOnNode ``

## `` RigVMController:ClearOverrideOnAllPinsOnNodes ``

Очищает переопределения для всех контактов в списке узлов

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ClearOverrideOnAllPinsOnNodes ``

## `` RigVMController:ClearOverrideOnPin ``

Очищает переопределение по указанному пути контакта

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ClearOverrideOnPin ``

## `` RigVMController:ClearOverrideOnPins ``

Очищает переопределения для указанного списка путей контактов

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPaths `` | `` TArray<FString> `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ClearOverrideOnPins ``

## `` RigVMController:ClearPinCategory ``

Удаляет категорию контакта. Эта категория актуальна только для пользовательского интерфейса и используется
для упорядочивания контактов в пользовательском интерфейсе узла и на панели сведений.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ClearPinCategory ``

## `` RigVMController:CloseUndoBracket ``

Закрывает скобку/транзакцию в пределах области отмены действия.
Это в первую очередь удобно для Python.
Это приводит к возникновению изменённого события UndoBracketClosed.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMController:CloseUndoBracket ``

## `` RigVMController:CollapseNodes ``

Переводит серию узлов в узел свёртывания

Результат — `` URigVMCollapseNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` InCollapseNodeName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bIsAggregate `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:CollapseNodes ``

## `` RigVMController:CreateFunctionVariant ``

Создаёт вариант функции с учётом названия существующего варианта функции

Результат — `` URigVMLibraryNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` InVariantName `` | `` FName `` | out, reference, const | `` None `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:CreateFunctionVariant ``

## `` RigVMController:DuplicateArrayPin ``

Дублирует контакт элемента массива.
Это приводит к возникновению изменённого события PinArraySizeChanged.

Результат — `` FString ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InArrayElementPinPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:DuplicateArrayPin ``

## `` RigVMController:EjectNodeFromPin ``

Извлекает последний внедрённый узел на контакте

Результат — `` URigVMNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:EjectNodeFromPin ``

## `` RigVMController:EnableReporting ``

Включает или отключает отчёты об ошибках для этого контроллера.

Результат — `` void ``.

Категория — RigVMController.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:EnableReporting ``

## `` RigVMController:ExpandLibraryNode ``

Разворачивает узел библиотеки до содержащихся в нём узлов

Результат — `` TArray<URigVMNode*> ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ExpandLibraryNode ``

## `` RigVMController:ExportNodeToText ``

Экспортирует указанный узел в виде текста

Результат — `` FString ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | const | — |
| `` bIncludeExteriorLinks `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ExportNodeToText ``

## `` RigVMController:ExportNodesToText ``

Экспортирует указанные узлы в виде текста

Результат — `` FString ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bIncludeExteriorLinks `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ExportNodesToText ``

## `` RigVMController:ExportSelectedNodesToText ``

Экспортирует выбранные узлы в виде текста

Результат — `` FString ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIncludeExteriorLinks `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ExportSelectedNodesToText ``

## `` RigVMController:FindGraphFunctionHeader ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMGraphFunctionHeader ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionIdentifier `` | `` FRigVMGraphFunctionIdentifier `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:FindGraphFunctionHeader ``

## `` RigVMController:FindGraphFunctionHeaderByName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMGraphFunctionHeader ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InHostPath `` | `` FString `` | — | — |
| `` InFunctionName `` | `` FName `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:FindGraphFunctionHeaderByName ``

## `` RigVMController:FindGraphFunctionIdentifier ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMGraphFunctionIdentifier ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InHostPath `` | `` FString `` | — | — |
| `` InFunctionName `` | `` FName `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:FindGraphFunctionIdentifier ``

## `` RigVMController:FindVariantsOfFunction ``

Возвращает все ссылки на варианты, связанные с заданной функцией

Результат — `` TArray<FRigVMVariantRef> ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMController:FindVariantsOfFunction ``

## `` RigVMController:GeneratePythonCommands ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMController:GeneratePythonCommands ``

## `` RigVMController:GetActionStack ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMActionStack* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMController:GetActionStack ``

## `` RigVMController:GetControllerForGraph ``

Возвращает другой контроллер для заданного граф.

Результат — `` URigVMController* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraph `` | `` URigVMGraph* `` | const | — |

`` /Script/RigVMDeveloper.RigVMController:GetControllerForGraph ``

## `` RigVMController:GetGraph ``

Возвращает редактируемую в настоящее время блок-схему этого контроллера.

Результат — `` URigVMGraph* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMController:GetGraph ``

## `` RigVMController:GetPinDefaultValue ``

Возвращает значение контакта по умолчанию с учётом пути контакта.

Результат — `` FString ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:GetPinDefaultValue ``

## `` RigVMController:GetRegisteredTemplates ``

Возвращает все зарегистрированные нотации шаблона

Результат — `` TArray<FString> ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMController:GetRegisteredTemplates ``

## `` RigVMController:GetRegisteredUnitStructs ``

Возвращает все зарегистрированные структуры единицы

Результат — `` TArray<UScriptStruct*> ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMController:GetRegisteredUnitStructs ``

## `` RigVMController:GetSchema ``

Возвращает схему, используемую этим контроллером

Результат — `` URigVMSchema* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMController:GetSchema ``

## `` RigVMController:GetTemplateForUnitStruct ``

Возвращает шаблон для заданной функции (или пустую строку)

Результат — `` FString ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunction `` | `` UScriptStruct* `` | — | — |
| `` InMethodName `` | `` FString `` | — | `` Execute `` |

`` /Script/RigVMDeveloper.RigVMController:GetTemplateForUnitStruct ``

## `` RigVMController:GetTopLevelGraph ``

Возвращает граф верхнего уровня

Результат — `` URigVMGraph* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMController:GetTopLevelGraph ``

## `` RigVMController:GetUnitStructsForTemplate ``

Возвращает все структуры поддерживаемых единиц для указанной нотации шаблона

Результат — `` TArray<UScriptStruct*> ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNotation `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMController:GetUnitStructsForTemplate ``

## `` RigVMController:ImportNodesFromText ``

Экспортирует указанные узлы в виде текста

Результат — `` TArray<FName> ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InText `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ImportNodesFromText ``

## `` RigVMController:InsertArrayPin ``

Вставляет контакт элемента массива в контакт массива.
Это приводит к возникновению изменённого события PinArraySizeChanged.

Результат — `` FString ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InArrayPinPath `` | `` FString `` | — | — |
| `` InIndex `` | `` int32 `` | — | `` -1 `` |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:InsertArrayPin ``

## `` RigVMController:IsFunctionPublic ``

Возвращает значение true, если функция отмечена как общедоступная в библиотеке функций

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMController:IsFunctionPublic ``

## `` RigVMController:IsReportingEnabled ``

Возвращает значение true, если отчётность включена

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMController:IsReportingEnabled ``

## `` RigVMController:IsTransacting ``

Возвращает значение true, если контроллер в данный момент совершает транзакцию

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMController:IsTransacting ``

## `` RigVMController:JoinFunctionVariant ``

Объединяет ГУИД функции с предоставленным для присоединения к набору вариантов

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:JoinFunctionVariant ``

## `` RigVMController:LocalizeFunction ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMLibraryNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionDefinition `` | `` FRigVMGraphFunctionIdentifier `` | out, reference, const | — |
| `` bLocalizeDependentPrivateFunctions `` | `` bool `` | — | `` true `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:LocalizeFunction ``

## `` RigVMController:LocalizeFunctionFromPath ``

Копирует объявление функции в локальную библиотеку функций этого графа

Результат — `` URigVMLibraryNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InHostPath `` | `` FString `` | — | — |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` bLocalizeDependentPrivateFunctions `` | `` bool `` | — | `` true `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:LocalizeFunctionFromPath ``

## `` RigVMController:LocalizeFunctions ``

Копирует серию объявлений функции в локальную библиотеку функций этого графа

Результат — `` TMap<FRigVMGraphFunctionIdentifier,URigVMLibraryNode*> ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionDefinitions `` | `` TArray<FRigVMGraphFunctionIdentifier> `` | — | — |
| `` bLocalizeDependentPrivateFunctions `` | `` bool `` | — | `` true `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:LocalizeFunctions ``

## `` RigVMController:MakeBindingsFromVariableNode ``

Преобразует узел переменной в одну или несколько привязок

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:MakeBindingsFromVariableNode ``

## `` RigVMController:MakeOptionsForWorkflow ``

создаёт структуру настроек для заданного рабочего процесса

Результат — `` URigVMUserWorkflowOptions* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSubject `` | `` UObject* `` | — | — |
| `` InWorkflow `` | `` FRigVMUserWorkflow `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMController:MakeOptionsForWorkflow ``

## `` RigVMController:MakeVariableNodeFromBinding ``

Преобразует привязку в узел переменной

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` InNodePosition `` | `` FVector2D `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:MakeVariableNodeFromBinding ``

## `` RigVMController:MarkExposedPinAsInputVariable ``

Отмечает открытый контакт как заданная входная переменная

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinName `` | `` FName `` | out, reference, const | — |
| `` bDefinedAsExternalVariable `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:MarkExposedPinAsInputVariable ``

## `` RigVMController:MarkFunctionAsPublic ``

Отметить функцию как общедоступную/закрытую в библиотеке функций

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` bInIsPublic `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:MarkFunctionAsPublic ``

## `` RigVMController:OpenUndoBracket ``

Открывает скобку/транзакцию в пределах области отмены действия для
ряда действий, которые необходимо выполнить за один шаг в
стеке отмены действия. Это в первую очередь удобно для Python.
Это приводит к возникновению изменённого события UndoBracketOpened.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTitle `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:OpenUndoBracket ``

## `` RigVMController:PerformUserWorkflow ``

Выполняет все действия, представляющие рабочий процесс

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorkflow `` | `` FRigVMUserWorkflow `` | out, reference, const | — |
| `` InOptions `` | `` URigVMUserWorkflowOptions* `` | const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:PerformUserWorkflow ``

## `` RigVMController:PopGraph ``

Выводит последнюю граф из стека.
Это приводит к возникновению изменённого события GraphChanged.

Результат — `` URigVMGraph* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:PopGraph ``

## `` RigVMController:PromoteCollapseNodeToFunctionReferenceNode ``

Переводит узел свёртывания в узел функции

Результат — `` FName ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` InExistingFunctionDefinitionPath `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:PromoteCollapseNodeToFunctionReferenceNode ``

## `` RigVMController:PromoteFunctionReferenceNodeToCollapseNode ``

Переводит узел свёртывания в узел функции

Результат — `` FName ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bRemoveFunctionDefinition `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:PromoteFunctionReferenceNodeToCollapseNode ``

## `` RigVMController:PromotePinToLocalVariable ``

Повышает контакт до локальной переменной

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bCreateVariableNode `` | `` bool `` | — | — |
| `` InNodePosition `` | `` FVector2D `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:PromotePinToLocalVariable ``

## `` RigVMController:PromotePinToVariable ``

Повышает контакт до переменной

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bCreateVariableNode `` | `` bool `` | — | — |
| `` InNodePosition `` | `` FVector2D `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:PromotePinToVariable ``

## `` RigVMController:PushGraph ``

Помещает новую блок-схему в стек
Это приводит к возникновению изменённого события GraphChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraph `` | `` URigVMGraph* `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:PushGraph ``

## `` RigVMController:Redo ``

Повторно выполняет последнее действие в стеке.
Примечание: на самом деле это следует использовать только для тестов элементов, вместо этого
используйте основной метод отмены действия в GEditor.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMController:Redo ``

## `` RigVMController:RefreshVariableNode ``

Обновляет узел переменных новыми данными

Результат — `` void ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObject `` | `` UObject* `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | — |
| `` bSetupOrphanPins `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:RefreshVariableNode ``

## `` RigVMController:RemoveAggregatePin ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveAggregatePin ``

## `` RigVMController:RemoveArrayPin ``

Удаляет контакт элемента массива из контакта массива.
Это приводит к возникновению изменённого события PinArraySizeChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InArrayElementPinPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveArrayPin ``

## `` RigVMController:RemoveExposedPin ``

Удаляет предоставленный контакт из графа, контролируемого этим параметром

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveExposedPin ``

## `` RigVMController:RemoveFunctionFromLibrary ``

Удаляет функцию из графа библиотеки функций

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveFunctionFromLibrary ``

## `` RigVMController:RemoveInjectedNode ``

Удаляет внедрённый узел.
Это приводит к возникновению изменённого события NodeRemoved.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bAsInput `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveInjectedNode ``

## `` RigVMController:RemoveLocalVariable ``

Удаляет локальную переменную из графа

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveLocalVariable ``

## `` RigVMController:RemoveNode ``

Удаляет узел из графа.
Это приводит к возникновению изменённого события NodeRemoved.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveNode ``

## `` RigVMController:RemoveNodeByName ``

Удаляет узел из графа с учётом названия узла.
Это приводит к возникновению изменённого события NodeRemoved.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveNodeByName ``

## `` RigVMController:RemoveNodes ``

Удаляет список узлов из графа
Это приводит к возникновению изменённого события NodeRemoved.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodes `` | `` TArray<URigVMNode*> `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveNodes ``

## `` RigVMController:RemoveNodesByName ``

Удаляет список узлов из графа с учётом имён
Это приводит к возникновению изменённого события NodeRemoved.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveNodesByName ``

## `` RigVMController:RemovePinCategory ``

Удаляет категорию контакта. Эта категория актуальна только для пользовательского интерфейса и используется
для упорядочивания контактов в пользовательском интерфейсе узла и на панели сведений.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InPinCategory `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemovePinCategory ``

## `` RigVMController:RemoveTagFromFunctionVariant ``

Добавляет тег к варианту функции

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` InTagName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveTagFromFunctionVariant ``

## `` RigVMController:RemoveTrait ``

Удаляет свойство из узла

Результат — `` bool ``.

Категория — RigVMController.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InTraitName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RemoveTrait ``

## `` RigVMController:RenameExposedPin ``

Переименовывает предоставленный контакт на графе, контролируемой этим параметром

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldPinName `` | `` FName `` | out, reference, const | — |
| `` InNewPinName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RenameExposedPin ``

## `` RigVMController:RenameFunction ``

Переименовывает функцию в библиотеке функций

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldFunctionName `` | `` FName `` | out, reference, const | — |
| `` InNewFunctionName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RenameFunction ``

## `` RigVMController:RenameLocalVariable ``

Переименовать локальную переменную из графа

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InNewVariableName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RenameLocalVariable ``

## `` RigVMController:RenameNode ``

Переименовывает узел в графе.
Это приводит к возникновению изменённого события NodeRenamed.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | — | — |
| `` InNewName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RenameNode ``

## `` RigVMController:RenameParameter ``

Переименовывает параметр в графе.
Это приводит к возникновению изменённого события ParameterRenamed.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldName `` | `` FName `` | out, reference, const | — |
| `` InNewName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:RenameParameter ``

## `` RigVMController:RenamePinCategory ``

Переименовывает категорию контакта. Эта категория актуальна только для пользовательского интерфейса и используется
для упорядочивания контактов в пользовательском интерфейсе узла и на панели сведений.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InOldPinCategory `` | `` FString `` | — | — |
| `` InNewPinCategory `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:RenamePinCategory ``

## `` RigVMController:RenameVariable ``

Переименовывает переменную в графе.
Это приводит к возникновению изменённого события VariableRenamed.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldName `` | `` FName `` | out, reference, const | — |
| `` InNewName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:RenameVariable ``

## `` RigVMController:ReplaceParameterNodeWithVariable ``

Обновляет узел переменных новыми данными

Результат — `` URigVMVariableNode* ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObject `` | `` UObject* `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:ReplaceParameterNodeWithVariable ``

## `` RigVMController:ResetDefaultValueForAllPinsOnNode ``

Сбрасывает значение по умолчанию всех контактов заданного узла.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ResetDefaultValueForAllPinsOnNode ``

## `` RigVMController:ResetDefaultValueForAllPinsOnNodes ``

Сбрасывает значение по умолчанию всех контактов списка узлов.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ResetDefaultValueForAllPinsOnNodes ``

## `` RigVMController:ResetDefaultValueForPins ``

Сбрасывает значение по умолчанию списка контактов с заданными путями контактов.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPaths `` | `` TArray<FString> `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ResetDefaultValueForPins ``

## `` RigVMController:ResetPinDefaultValue ``

Сбрасывает значение контакта по умолчанию с учётом пути контакта.
Это приводит к возникновению изменённого события PinDefaultValueChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ResetPinDefaultValue ``

## `` RigVMController:ResolveWildCardPin ``

Преобразует контакт подстановочного символа в любом узле

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:ResolveWildCardPin ``

## `` RigVMController:SelectLinkedNodes ``

Выбирает связанные узлы по названиям входных узлов

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bSelectSourceNodes `` | `` bool `` | — | — |
| `` bClearSelection `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SelectLinkedNodes ``

## `` RigVMController:SelectNode ``

Выбирает одиночный узел в графе.
Это приводит к возникновению изменённого события NodeSelected / NodeDeselected.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | — | — |
| `` bSelect `` | `` bool `` | — | `` true `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SelectNode ``

## `` RigVMController:SelectNodeByName ``

Выбирает отдельный узел в графе по названию.
Это приводит к возникновению изменённого события NodeSelected/NodeDeselected.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` bSelect `` | `` bool `` | — | `` true `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:SelectNodeByName ``

## `` RigVMController:SelectNodeIslands ``

Выбирает изолированные группы (острова) узлов по названиям входных узлов

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bClearSelection `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SelectNodeIslands ``

## `` RigVMController:SetActionStack ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActionStack `` | `` URigVMActionStack* `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:SetActionStack ``

## `` RigVMController:SetArrayPinSize ``

Устанавливает размер контакта массива.
Это приводит к возникновению изменённого события PinArraySizeChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InArrayPinPath `` | `` FString `` | — | — |
| `` InSize `` | `` int32 `` | — | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetArrayPinSize ``

## `` RigVMController:SetCommentText ``

Устанавливает текст комментария и свойства узла комментария в графе.
Это приводит к возникновению изменённого события CommentTextChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | — | — |
| `` InCommentText `` | `` FString `` | — | — |
| `` InCommentFontSize `` | `` int32 `` | out, reference, const | — |
| `` bInCommentBubbleVisible `` | `` bool `` | out, reference, const | — |
| `` bInCommentColorBubble `` | `` bool `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetCommentText ``

## `` RigVMController:SetCommentTextByName ``

Устанавливает текст комментария и свойства узла комментария в графе по названию.
Это приводит к возникновению изменённого события CommentTextChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InCommentText `` | `` FString `` | — | — |
| `` InCommentFontSize `` | `` int32 `` | out, reference, const | — |
| `` bInCommentBubbleVisible `` | `` bool `` | out, reference, const | — |
| `` bInCommentColorBubble `` | `` bool `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetCommentTextByName ``

## `` RigVMController:SetExposedPinIndex ``

Устанавливает индекс предоставленного контакта. Можно использовать для перемещения контакта вверх и вниз по узлу.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinName `` | `` FName `` | out, reference, const | — |
| `` InNewIndex `` | `` int32 `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetExposedPinIndex ``

## `` RigVMController:SetFunctionIsPure ``

Определяет, является ли функция чистой (без контактов выполнения) или изменяемой (содержит контакты выполнения).
Вызвать это на контроллере библиотеки функций.
Возвращает true, если чистота функции успешно изменена.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` bIsPure `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetFunctionIsPure ``

## `` RigVMController:SetGraph ``

Устанавливает редактируемый в настоящее время граф этого контроллера.
Это приводит к возникновению изменённого события GraphChanged.

Результат — `` void ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraph `` | `` URigVMGraph* `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:SetGraph ``

## `` RigVMController:SetIsRunningUnitTest ``

Вспомогательная функция для отключения серии проверок, которые можно игнорировать во время теста узла

Результат — `` void ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsRunning `` | `` bool `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:SetIsRunningUnitTest ``

## `` RigVMController:SetLocalVariableDefaultValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetLocalVariableDefaultValue ``

## `` RigVMController:SetLocalVariableIndex ``

Переупорядочить локальную переменную в соответствии с новым индексом (адаптер UFUNCTION — преобразует имя в ГУИД)

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InNewIndex `` | `` int32 `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetLocalVariableIndex ``

## `` RigVMController:SetLocalVariableType ``

Устанавливает тип локальной переменной

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObject `` | `` UObject* `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetLocalVariableType ``

## `` RigVMController:SetLocalVariableTypeFromObjectPath ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` InCPPTypeObjectPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetLocalVariableTypeFromObjectPath ``

## `` RigVMController:SetNodeCategory ``

Устанавливает категорию узла в графе.
Это приводит к возникновению изменённого события NodeCategoryChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMCollapseNode* `` | — | — |
| `` InCategory `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeCategory ``

## `` RigVMController:SetNodeCategoryByName ``

Устанавливает категорию узла в графе.
Это приводит к возникновению изменённого события NodeCategoryChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InCategory `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeCategoryByName ``

## `` RigVMController:SetNodeColor ``

Устанавливает цвет узла в графе.
Это приводит к возникновению изменённого события NodeColorChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | — | — |
| `` InColor `` | `` FLinearColor `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeColor ``

## `` RigVMController:SetNodeColorByName ``

Устанавливает цвет узла в графе по названию.
Это приводит к возникновению изменённого события NodeColorChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InColor `` | `` FLinearColor `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeColorByName ``

## `` RigVMController:SetNodeDescription ``

Устанавливает описание функции узла в графе.
Это приводит к возникновению изменённого события NodeDescriptionChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMCollapseNode* `` | — | — |
| `` InDescription `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeDescription ``

## `` RigVMController:SetNodeDescriptionByName ``

Устанавливает ключевые слова узла в блок-схеме.
Это приводит к возникновению изменённого события NodeDescriptionChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InDescription `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeDescriptionByName ``

## `` RigVMController:SetNodeKeywords ``

Устанавливает ключевые слова узла в блок-схеме.
Это приводит к возникновению изменённого события NodeKeywordsChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMCollapseNode* `` | — | — |
| `` InKeywords `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeKeywords ``

## `` RigVMController:SetNodeKeywordsByName ``

Устанавливает ключевые слова узла в блок-схеме.
Это приводит к возникновению изменённого события NodeKeywordsChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InKeywords `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeKeywordsByName ``

## `` RigVMController:SetNodeLayout ``

Применяет полную компоновку узла к узлу

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InLayout `` | `` FRigVMNodeLayout `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeLayout ``

## `` RigVMController:SetNodePosition ``

Устанавливает положение узла в графе.
Это приводит к возникновению изменённого события NodePositionChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | — | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodePosition ``

## `` RigVMController:SetNodePositionByName ``

Устанавливает положение узла в графе по названию.
Это приводит к возникновению изменённого события NodePositionChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InPosition `` | `` FVector2D `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodePositionByName ``

## `` RigVMController:SetNodeSelection ``

Выбирает узел с учётом выбора.
Это может привести к возникновению нескольких изменённых событий NodeDeselected.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeSelection ``

## `` RigVMController:SetNodeSize ``

Устанавливает размер узла в графе.
Это приводит к возникновению изменённого события NodeSizeChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | — | — |
| `` InSize `` | `` FVector2D `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeSize ``

## `` RigVMController:SetNodeSizeByName ``

Устанавливает размер узла в графе по названию.
Это приводит к возникновению изменённого события NodeSizeChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InSize `` | `` FVector2D `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeSizeByName ``

## `` RigVMController:SetNodeTitle ``

Устанавливает заголовок исходного узла в графе.
Некоторые узлы генерируют пользовательские заголовки узлов, переопределяющие эту настройку.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | — | — |
| `` InNodeTitle `` | `` FString `` | const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeTitle ``

## `` RigVMController:SetNodeTitleByName ``

Устанавливает заголовок исходного узла в графе.
Некоторые узлы генерируют пользовательские заголовки узлов, переопределяющие эту настройку.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InNodeTitle `` | `` FString `` | const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetNodeTitleByName ``

## `` RigVMController:SetPinCategory ``

Задаёт категорию контакта. Эта категория актуальна только для пользовательского интерфейса и используется
для упорядочивания контактов в пользовательском интерфейсе узла и на панели сведений.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` InCategory `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetPinCategory ``

## `` RigVMController:SetPinCategoryExpansion ``

Изменяет состояние раскрытия категории контактов. Эта категория актуальна только для пользовательского интерфейса и используется
для упорядочивания контактов в пользовательском интерфейсе узла и на панели сведений.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InPinCategory `` | `` FString `` | — | — |
| `` bIsExpanded `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetPinCategoryExpansion ``

## `` RigVMController:SetPinCategoryIndex ``

Изменяет индекс категории контактов. Эта категория актуальна только для пользовательского интерфейса и используется
для упорядочивания контактов в пользовательском интерфейсе узла и на панели сведений.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |
| `` InPinCategory `` | `` FString `` | — | — |
| `` InNewIndex `` | `` int32 `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetPinCategoryIndex ``

## `` RigVMController:SetPinDefaultValue ``

Устанавливает значение контакта по умолчанию с учётом пути контакта.
Это приводит к возникновению изменённого события PinDefaultValueChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` InDefaultValue `` | `` FString `` | — | — |
| `` bResizeArrays `` | `` bool `` | — | `` true `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bMergeUndoAction `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bSetValueOnLinkedPins `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:SetPinDefaultValue ``

## `` RigVMController:SetPinDisplayName ``

Задаёт отображаемое название контакта. Отображаемое название используется только в интерфейсе.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` InDisplayName `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetPinDisplayName ``

## `` RigVMController:SetPinExpansion ``

Устанавливает возможность развёртывания контакта.
Это приводит к возникновению изменённого события PinExpansionChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bIsExpanded `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetPinExpansion ``

## `` RigVMController:SetPinIndexInCategory ``

Изменяет состояние раскрытия категории контактов. Эта категория актуальна только для пользовательского интерфейса и используется
для упорядочивания контактов в пользовательском интерфейсе узла и на панели сведений.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` InIndexInCategory `` | `` int32 `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetPinIndexInCategory ``

## `` RigVMController:SetPinIsWatched ``

Устанавливает возможность (или отсутствие возможности) просматривать контакт
Это приводит к возникновению изменённого события PinWatchedChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bIsWatched `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:SetPinIsWatched ``

## `` RigVMController:SetRemappedVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionRefNode `` | `` URigVMFunctionReferenceNode* `` | — | — |
| `` InInnerVariableName `` | `` FName `` | out, reference, const | — |
| `` InOuterVariableName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMController:SetRemappedVariable ``

## `` RigVMController:SetSchema ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVMController.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSchema `` | `` URigVMSchema* `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:SetSchema ``

## `` RigVMController:SetSchemaClass ``

Устанавливает класс схемы на контроллере

Результат — `` void ``.

Категория — RigVMController.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSchemaClass `` | `` TSubclassOf<URigVMSchema> `` | — | — |

`` /Script/RigVMDeveloper.RigVMController:SetSchemaClass ``

## `` RigVMController:SetUnitNodeDefaults ``

Добавляет узел функции/структуры к отредактированному графу.
UnitNode представляет декларацию RIGVM_METHOD в USTRUCT.
Это приводит к возникновению изменённого события NodeAdded.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMUnitNode* `` | — | — |
| `` InDefaults `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SetUnitNodeDefaults ``

## `` RigVMController:SplitFunctionVariant ``

Сбрасывает значение ГУИД функции на новое и отделяет его от прежнего набора вариантов

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SplitFunctionVariant ``

## `` RigVMController:SwapAllFunctionReferences ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldFunctionIdentifier `` | `` FRigVMGraphFunctionIdentifier `` | out, reference, const | — |
| `` InNewFunctionIdentifier `` | `` FRigVMGraphFunctionIdentifier `` | out, reference, const | — |
| `` bSetupOrphanPins `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SwapAllFunctionReferences ``

## `` RigVMController:SwapFunctionReference ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionReferenceNode `` | `` URigVMFunctionReferenceNode* `` | — | — |
| `` InNewFunctionIdentifier `` | `` FRigVMGraphFunctionIdentifier `` | out, reference, const | — |
| `` bSetupOrphanPins `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SwapFunctionReference ``

## `` RigVMController:SwapFunctionReferenceByName ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionReferenceNodeName `` | `` FName `` | out, reference, const | — |
| `` InNewFunctionIdentifier `` | `` FRigVMGraphFunctionIdentifier `` | out, reference, const | — |
| `` bSetupOrphanPins `` | `` bool `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:SwapFunctionReferenceByName ``

## `` RigVMController:UnbindPinFromVariable ``

Удаляет привязку контакта к переменной.
Это приводит к возникновению изменённого события PinBoundVariableChanged.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:UnbindPinFromVariable ``

## `` RigVMController:Undo ``

Отменяет выполнение последнего действия в стеке.
Примечание: на самом деле это следует использовать только для тестов элементов, вместо этого
используйте основной метод отмены действия в GEditor.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

`` /Script/RigVMDeveloper.RigVMController:Undo ``

## `` RigVMController:UnresolveTemplateNodes ``

Превращает преобразованные узлы на основе шаблонов обратно в шаблоны.

Результат — `` bool ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:UnresolveTemplateNodes ``

## `` RigVMController:UpgradeNodes ``

Обновляет набор узлов каждой соответствующей следующей известной версией

Результат — `` TArray<URigVMNode*> ``.

Категория — RigVMController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bRecursive `` | `` bool `` | — | `` true `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMController:UpgradeNodes ``

## `` RigVMEditorAsset:AddMemberVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — VM.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` bIsPublic `` | `` bool `` | — | `` false `` |
| `` bIsReadOnly `` | `` bool `` | — | `` false `` |
| `` InDefaultValue `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMEditorAsset:AddMemberVariable ``

## `` RigVMEditorAsset:AddModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMGraph* ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FString `` | — | `` Rig Graph `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMEditorAsset:AddModel ``

## `` RigVMEditorAsset:BulkRemoveMemberVariables ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VM.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMEditorAsset:BulkRemoveMemberVariables ``

## `` RigVMEditorAsset:ChangeMemberVariableType ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VM.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |
| `` InCPPType `` | `` FString `` | — | — |
| `` bIsPublic `` | `` bool `` | — | `` false `` |
| `` bIsReadOnly `` | `` bool `` | — | `` false `` |
| `` InDefaultValue `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMEditorAsset:ChangeMemberVariableType ``

## `` RigVMEditorAsset:CreateRigVMHost ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMHost* ``.

Категория — VM.

Флаги — Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMEditorAsset:CreateRigVMHost ``

## `` RigVMEditorAsset:GeneratePythonCommands ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMEditorAsset:GeneratePythonCommands ``

## `` RigVMEditorAsset:GetAllModels ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMGraph*> ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetAllModels ``

## `` RigVMEditorAsset:GetAssetVariables ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigVMGraphVariableDescription> ``.

Категория — VM.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetAssetVariables ``

## `` RigVMEditorAsset:GetAssetVariant ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMVariant ``.

Категория — VM.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetAssetVariant ``

## `` RigVMEditorAsset:GetAssetVariantRef ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMVariantRef ``.

Категория — VM.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetAssetVariantRef ``

## `` RigVMEditorAsset:GetAutoVMRecompile ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetAutoVMRecompile ``

## `` RigVMEditorAsset:GetController ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMController* ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraph `` | `` URigVMGraph* `` | const | `` None `` |

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetController ``

## `` RigVMEditorAsset:GetControllerByName ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMController* ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraphName `` | `` FString `` | const | — |

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetControllerByName ``

## `` RigVMEditorAsset:GetDefaultModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMGraph* ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetDefaultModel ``

## `` RigVMEditorAsset:GetFocusedModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMGraph* ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetFocusedModel ``

## `` RigVMEditorAsset:GetLocalFunctionLibrary ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMFunctionLibrary* ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetLocalFunctionLibrary ``

## `` RigVMEditorAsset:GetMatchingVariants ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigVMVariantRef> ``.

Категория — Variants.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetMatchingVariants ``

## `` RigVMEditorAsset:GetModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMGraph* ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEdGraph `` | `` UEdGraph* `` | const | `` None `` |

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetModel ``

## `` RigVMEditorAsset:GetOrCreateController ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMController* ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraph `` | `` URigVMGraph* `` | — | `` None `` |

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetOrCreateController ``

## `` RigVMEditorAsset:GetOrCreateLocalFunctionLibrary ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMFunctionLibrary* ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMEditorAsset:GetOrCreateLocalFunctionLibrary ``

## `` RigVMEditorAsset:JoinAssetVariant ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Variants.

Флаги — Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMEditorAsset:JoinAssetVariant ``

## `` RigVMEditorAsset:RecompileVM ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Asset.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMEditorAsset:RecompileVM ``

## `` RigVMEditorAsset:RecompileVMIfRequired ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMEditorAsset:RecompileVMIfRequired ``

## `` RigVMEditorAsset:RemoveMemberVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VM.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMEditorAsset:RemoveMemberVariable ``

## `` RigVMEditorAsset:RemoveModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FString `` | — | `` Rig Graph `` |
| `` bSetupUndoRedo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMEditorAsset:RemoveModel ``

## `` RigVMEditorAsset:RenameMemberVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VM.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldName `` | `` FName `` | out, reference, const | — |
| `` InNewName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMEditorAsset:RenameMemberVariable ``

## `` RigVMEditorAsset:RequestAutoVMRecompilation ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMEditorAsset:RequestAutoVMRecompilation ``

## `` RigVMEditorAsset:RequestRigVMInit ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMEditorAsset:RequestRigVMInit ``

## `` RigVMEditorAsset:SetAutoVMRecompile ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Asset.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bAutoRecompile `` | `` bool `` | — | — |

`` /Script/RigVMDeveloper.RigVMEditorAsset:SetAutoVMRecompile ``

## `` RigVMEditorAsset:SetVariableIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VM.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |
| `` NewIndex `` | `` int32 `` | — | — |

`` /Script/RigVMDeveloper.RigVMEditorAsset:SetVariableIndex ``

## `` RigVMEditorAsset:SplitAssetVariant ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Variants.

Флаги — Native, Public, BlueprintCallable.

`` /Script/RigVMDeveloper.RigVMEditorAsset:SplitAssetVariant ``

## `` RigVMEnumNode:GetCPPType ``

Возвращает тип данных C++ параметра

Результат — `` FString ``.

Категория — RigVMEnumNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEnumNode:GetCPPType ``

## `` RigVMEnumNode:GetCPPTypeObject ``

Возвращает структуру типа данных C++ параметра (или nullptr)

Результат — `` UObject* ``.

Категория — RigVMEnumNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEnumNode:GetCPPTypeObject ``

## `` RigVMEnumNode:GetEnum ``

Возвращает само перечисление

Результат — `` UEnum* ``.

Категория — RigVMEnumNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMEnumNode:GetEnum ``

## `` RigVMFunctionLibrary:FindFunction ``

Находит функцию по названию

Результат — `` URigVMLibraryNode* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMFunctionLibrary:FindFunction ``

## `` RigVMFunctionLibrary:FindFunctionForNode ``

Находит функцию по узлу в пределах функции (или её вложенного графа)

Результат — `` URigVMLibraryNode* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | — | — |

`` /Script/RigVMDeveloper.RigVMFunctionLibrary:FindFunctionForNode ``

## `` RigVMFunctionLibrary:GetFunctions ``

Возвращает все сохранённые функции

Результат — `` TArray<URigVMLibraryNode*> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMFunctionLibrary:GetFunctions ``

## `` RigVMFunctionLibrary:GetReferencePathsForFunction ``

Возвращает все ссылки для функции с указанным именем

Результат — `` TArray<FString> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMFunctionLibrary:GetReferencePathsForFunction ``

## `` RigVMFunctionLibrary:GetReferencesForFunction ``

Возвращает все ссылки для функции с указанным именем

Результат — `` TArray<TSoftObjectPtr<URigVMFunctionReferenceNode> > ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMFunctionLibrary:GetReferencesForFunction ``

## `` RigVMFunctionReferenceNode:GetReferencedFunctionHeader_ForBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMGraphFunctionHeader ``.

Категория — RigVMLibraryNode.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMFunctionReferenceNode:GetReferencedFunctionHeader_ForBlueprint ``

## `` RigVMGraph:ContainsLink ``

Возвращает знаение true, если граф содержит ссылку с представлением строки

Результат — `` bool ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPathRepresentation `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMGraph:ContainsLink ``

## `` RigVMGraph:FindLink ``

Возвращает связь с учетом представления её строки,
например "NodeA.Color.R -> NodeB.Translation.X"

Результат — `` URigVMLink* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLinkPinPathRepresentation `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMGraph:FindLink ``

## `` RigVMGraph:FindNode ``

Возвращает узел с учётом его пути (или nullptr).
(на данный момент это то же самое, что и поиск узла по его имени.)

Результат — `` URigVMNode* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodePath `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMGraph:FindNode ``

## `` RigVMGraph:FindNodeByName ``

Возвращает узел с учётом его названия (или nullptr).

Результат — `` URigVMNode* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMGraph:FindNodeByName ``

## `` RigVMGraph:FindPin ``

Возвращает контакт с учётом его пути, например "Node.Color.R".

Результат — `` URigVMPin* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMGraph:FindPin ``

## `` RigVMGraph:GetContainedGraphs ``

Возвращает все содержащиеся блок-схемы

Результат — `` TArray<URigVMGraph*> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bRecursive `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMGraph:GetContainedGraphs ``

## `` RigVMGraph:GetDefaultFunctionLibrary ``

Возвращает библиотеку функций, доступную локально

Результат — `` URigVMFunctionLibrary* ``.

Категория — RigVMGraph.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetDefaultFunctionLibrary ``

## `` RigVMGraph:GetEntryNode ``

Возвращает входной узел этой блок-схемы

Результат — `` URigVMFunctionEntryNode* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetEntryNode ``

## `` RigVMGraph:GetEventNames ``

Возвращает массив имён событий

Результат — `` TArray<FName> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetEventNames ``

## `` RigVMGraph:GetGraphDepth ``

Возвращает родительскую граф корневого / верхнего уровня для этого графа (или эту граф, если она является корневой)

Результат — `` int32 ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetGraphDepth ``

## `` RigVMGraph:GetGraphName ``

Возвращает название этого графа (как определено в пути к узлу)

Результат — `` FString ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetGraphName ``

## `` RigVMGraph:GetInputArguments ``

Возвращает входные аргументы этой блок-схемы

Результат — `` TArray<FRigVMGraphVariableDescription> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetInputArguments ``

## `` RigVMGraph:GetInputVariables ``

Возвращает входящие переменные этой функции

Результат — `` TArray<FRigVMGraphVariableDescription> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetInputVariables ``

## `` RigVMGraph:GetLinks ``

Возвращает все связи в этом графе.

Результат — `` TArray<URigVMLink*> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetLinks ``

## `` RigVMGraph:GetLocalVariables ``

Возвращает локальные переменные этой функции

Результат — `` TArray<FRigVMGraphVariableDescription> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIncludeInputArguments `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMGraph:GetLocalVariables ``

## `` RigVMGraph:GetNodePath ``

Возвращает путь к этому графу, как определено в узлах вызова

Результат — `` FString ``.

Категория — RigVMGraph.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetNodePath ``

## `` RigVMGraph:GetNodes ``

Возвращает все узлы в этом графе.

Результат — `` TArray<URigVMNode*> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetNodes ``

## `` RigVMGraph:GetOutputArguments ``

Возвращает выходные аргументы этой блок-схемы

Результат — `` TArray<FRigVMGraphVariableDescription> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetOutputArguments ``

## `` RigVMGraph:GetParentGraph ``

Возвращает родительскую блок-схему этой блок-схемы

Результат — `` URigVMGraph* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetParentGraph ``

## `` RigVMGraph:GetReturnNode ``

Возвращает возвратный узел этой блок-схемы

Результат — `` URigVMFunctionReturnNode* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetReturnNode ``

## `` RigVMGraph:GetRootGraph ``

Возвращает родительскую граф корневого / верхнего уровня для этого графа (или эту граф, если она является корневой)

Результат — `` URigVMGraph* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetRootGraph ``

## `` RigVMGraph:GetSchema ``

Возвращает схему, используемую этим графом

Результат — `` URigVMSchema* ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetSchema ``

## `` RigVMGraph:GetSchemaClass ``

Возвращает класс схемы, используемой этим графом

Результат — `` TSubclassOf<URigVMSchema> ``.

Категория — RigVMGraph.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetSchemaClass ``

## `` RigVMGraph:GetSelectNodes ``

Возвращает названия всех выбранных в настоящее время узлов.

Результат — `` TArray<FName> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetSelectNodes ``

## `` RigVMGraph:GetVariableDescriptions ``

Возвращает список уникальных описаний переменных в пределах этого графа.
Разные узлы переменных могут иметь одно и то же описание.

Результат — `` TArray<FRigVMGraphVariableDescription> ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:GetVariableDescriptions ``

## `` RigVMGraph:IsNodeHighlighted ``

Возвращает true, если узел соответствует текущему выбранному подмножеству

Результат — `` bool ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMGraph:IsNodeHighlighted ``

## `` RigVMGraph:IsNodeSelected ``

Возвращает значение true, если выбирается узел с заданным именем.

Результат — `` bool ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodeName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMGraph:IsNodeSelected ``

## `` RigVMGraph:IsRootGraph ``

Возвращает "true", если эта граф является графом корневого / верхнего уровня

Результат — `` bool ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:IsRootGraph ``

## `` RigVMGraph:IsTopLevelGraph ``

Возвращает "true", если эта граф является графом верхнего уровня

Результат — `` bool ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMGraph:IsTopLevelGraph ``

## `` RigVMGraph:SetDefaultFunctionLibrary ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionLibrary `` | `` URigVMFunctionLibrary* `` | — | — |

`` /Script/RigVMDeveloper.RigVMGraph:SetDefaultFunctionLibrary ``

## `` RigVMGraph:SetSchemaClass ``

Устанавливает класс схема в графе

Результат — `` void ``.

Категория — RigVMGraph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSchemaClass `` | `` TSubclassOf<URigVMSchema> `` | — | — |

`` /Script/RigVMDeveloper.RigVMGraph:SetSchemaClass ``

## `` RigVMGraphModifiedDynamicEvent__DelegateSignature ``

A dynamic delegate for subscribing / reacting to graph modifications (used for Python integration).

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NotifType `` | `` ERigVMGraphNotifType `` | — | — |
| `` Graph `` | `` URigVMGraph* `` | — | — |
| `` Subject `` | `` UObject* `` | — | — |

`` /Script/RigVMDeveloper.RigVMGraphModifiedDynamicEvent__DelegateSignature ``

## `` RigVMInjectionInfo:GetGraph ``

Возвращает блок-схему этого внедрённого узла.

Результат — `` URigVMGraph* ``.

Категория — RigVMInjectionInfo.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMInjectionInfo:GetGraph ``

## `` RigVMInjectionInfo:GetPin ``

Возвращает контакт этого внедрённого узла.

Результат — `` URigVMPin* ``.

Категория — RigVMInjectionInfo.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMInjectionInfo:GetPin ``

## `` RigVMInvokeEntryNode:GetEntryName ``

Возвращает название записи для выполнения

Результат — `` FName ``.

Категория — RigVMInvokeEntryNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMInvokeEntryNode:GetEntryName ``

## `` RigVMLibraryNode:ContainsLocalVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMLibraryNode.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariableName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMLibraryNode:ContainsLocalVariable ``

## `` RigVMLibraryNode:GetContainedGraph ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMGraph* ``.

Категория — RigVMLibraryNode.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLibraryNode:GetContainedGraph ``

## `` RigVMLibraryNode:GetFunctionVariant ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMVariant ``.

Категория — RigVMLibraryNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLibraryNode:GetFunctionVariant ``

## `` RigVMLibraryNode:GetFunctionVariantRef ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigVMVariantRef ``.

Категория — RigVMLibraryNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLibraryNode:GetFunctionVariantRef ``

## `` RigVMLibraryNode:GetLibrary ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMFunctionLibrary* ``.

Категория — RigVMLibraryNode.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLibraryNode:GetLibrary ``

## `` RigVMLibraryNode:GetMatchingVariants ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigVMVariantRef> ``.

Категория — RigVMLibraryNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLibraryNode:GetMatchingVariants ``

## `` RigVMLink:GetGraph ``

Возвращает граф, которому принадлежит связь

Результат — `` URigVMGraph* ``.

Категория — RigVMLink.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLink:GetGraph ``

## `` RigVMLink:GetGraphDepth ``

Возвращает глубину вложения графа для этой ссылки

Результат — `` int32 ``.

Категория — RigVMLink.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLink:GetGraphDepth ``

## `` RigVMLink:GetLinkIndex ``

Возвращает текущий индекс этой ссылки в пределах графа-владельца.

Результат — `` int32 ``.

Категория — RigVMLink.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLink:GetLinkIndex ``

## `` RigVMLink:GetOppositePin ``

Возвращает противоположный контакт этой связи с учётом одного из рёбер (или nullptr)

Результат — `` URigVMPin* ``.

Категория — RigVMLink.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPin `` | `` URigVMPin* `` | const | — |

`` /Script/RigVMDeveloper.RigVMLink:GetOppositePin ``

## `` RigVMLink:GetPinPathRepresentation ``

Возвращает строковое представление ссылки,
например: "NodeA.Color.R -> NodeB.Translation.X"
примечание: можно снова разделить с помощью SplitPinPathRepresentation

Результат — `` FString ``.

Категория — RigVMLink.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLink:GetPinPathRepresentation ``

## `` RigVMLink:GetSourceNode ``

Возвращает исходный узел этой ссылки (или nullptr)

Результат — `` URigVMNode* ``.

Категория — RigVMLink.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLink:GetSourceNode ``

## `` RigVMLink:GetSourcePin ``

Возвращает исходный контакт этой ссылки (или nullptr)

Результат — `` URigVMPin* ``.

Категория — RigVMLink.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLink:GetSourcePin ``

## `` RigVMLink:GetTargetNode ``

Возвращает целевой узел этой ссылки (или nullptr)

Результат — `` URigVMNode* ``.

Категория — RigVMLink.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLink:GetTargetNode ``

## `` RigVMLink:GetTargetPin ``

Возвращает целевой контакт этой ссылки (или nullptr)

Результат — `` URigVMPin* ``.

Категория — RigVMLink.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMLink:GetTargetPin ``

## `` RigVMNode:CanBeUpgraded ``

возвращает значение true, если узел можно обновить

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:CanBeUpgraded ``

## `` RigVMNode:CanOnlyExistOnce ``

Возвращает значение true, если этот узел может существовать в составе блок-схемы только в одном экземпляре

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:CanOnlyExistOnce ``

## `` RigVMNode:ExecutionIsHaltedAtThisNode ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:ExecutionIsHaltedAtThisNode ``

## `` RigVMNode:FindExecutePin ``

Возвращает контакт, выполняемый первым

Результат — `` URigVMPin* ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:FindExecutePin ``

## `` RigVMNode:FindFunctionForNode ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMLibraryNode* ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:FindFunctionForNode ``

## `` RigVMNode:FindPin ``

Возвращает контакт с учётом его частичного пути ниже
этого узла (например: "Color.R")

Результат — `` URigVMPin* ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMNode:FindPin ``

## `` RigVMNode:FindRootPinByName ``

Возвращает корневой контакт по его названию

Результат — `` URigVMPin* ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMNode:FindRootPinByName ``

## `` RigVMNode:GetAggregateInputs ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMNode.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetAggregateInputs ``

## `` RigVMNode:GetAggregateOutputs ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMNode.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetAggregateOutputs ``

## `` RigVMNode:GetAllPinsRecursively ``

Возвращает все контакты этого узла (включая подконтакты).

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetAllPinsRecursively ``

## `` RigVMNode:GetEventName ``

Возвращает имя события

Результат — `` FName ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetEventName ``

## `` RigVMNode:GetFirstAggregatePin ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMPin* ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetFirstAggregatePin ``

## `` RigVMNode:GetGraph ``

Возвращает блок-схему этого узла

Результат — `` URigVMGraph* ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetGraph ``

## `` RigVMNode:GetGraphDepth ``

Возвращает глубину вложения графа для этого узла

Результат — `` int32 ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetGraphDepth ``

## `` RigVMNode:GetInjectionInfo ``

Возвращает данные внедрения этого узла (или nullptr)

Результат — `` URigVMInjectionInfo* ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetInjectionInfo ``

## `` RigVMNode:GetLinkedSourceNodes ``

Возвращает список узлов, подключённых в качестве исходных к
этому целевому узлу.

Результат — `` TArray<URigVMNode*> ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetLinkedSourceNodes ``

## `` RigVMNode:GetLinkedTargetNodes ``

Возвращает список узлов, подключённых в качестве целевых к
этому исходному узлу.

Результат — `` TArray<URigVMNode*> ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetLinkedTargetNodes ``

## `` RigVMNode:GetLinks ``

Возвращает все ссылки на любой контакт в этом узле

Результат — `` TArray<URigVMLink*> ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetLinks ``

## `` RigVMNode:GetNextAggregateName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — RigVMNode.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLastAggregatePinName `` | `` FName `` | out, reference, const | — |

`` /Script/RigVMDeveloper.RigVMNode:GetNextAggregateName ``

## `` RigVMNode:GetNodeColor ``

Возвращает цвет этого узла — используется для интерфейса.

Результат — `` FLinearColor ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetNodeColor ``

## `` RigVMNode:GetNodeIndex ``

Возвращает текущий индекс узла в пределах графа.

Результат — `` int32 ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetNodeIndex ``

## `` RigVMNode:GetNodeLayout ``

Возвращает компоновку контактов в пользовательском интерфейсе для этого узла

Результат — `` FRigVMNodeLayout ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIncludeEmptyCategories `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMNode:GetNodeLayout ``

## `` RigVMNode:GetNodePath ``

Возвращает строку, разделённую точкой, в которой содержатся все
имена, используемые для обращения к этому узлу в пределах графа.
(на данный момент совпадает с именем узла)

Результат — `` FString ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bRecursive `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMNode:GetNodePath ``

## `` RigVMNode:GetNodeSubTitle ``

Получить подзаголовок узла

Результат — `` FString ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetNodeSubTitle ``

## `` RigVMNode:GetNodeTitle ``

Возвращает заголовок этого узла — используется для интерфейса.

Результат — `` FString ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetNodeTitle ``

## `` RigVMNode:GetOppositeAggregatePin ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMPin* ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetOppositeAggregatePin ``

## `` RigVMNode:GetOrphanedPins ``

Возвращает все потерянные контакты верхнего уровня для этого узла.

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetOrphanedPins ``

## `` RigVMNode:GetParentPinCategories ``

Возвращает все родительские категории заданного

Результат — `` TArray<FString> ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCategory `` | `` FString `` | const | — |
| `` bOnlyExisting `` | `` bool `` | — | `` false `` |
| `` bIncludeSelf `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMNode:GetParentPinCategories ``

## `` RigVMNode:GetParentPinCategory ``

Возвращает категорию родительского контакта заданной категории (или пустую строку, если родительского элемента нет)

Результат — `` FString ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCategory `` | `` FString `` | const | — |
| `` bOnlyExisting `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMNode:GetParentPinCategory ``

## `` RigVMNode:GetPinCategories ``

Возвращает все определённые пользователем категории этого узла

Результат — `` TArray<FString> ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetPinCategories ``

## `` RigVMNode:GetPinCategoryName ``

Возвращает название категории контакта.

Результат — `` FString ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCategory `` | `` FString `` | const | — |

`` /Script/RigVMDeveloper.RigVMNode:GetPinCategoryName ``

## `` RigVMNode:GetPins ``

Возвращает все контакты верхнего уровня для этого узла.

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetPins ``

## `` RigVMNode:GetPinsForCategory ``

Возвращает все контакты для заданной категории

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCategory `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMNode:GetPinsForCategory ``

## `` RigVMNode:GetPosition ``

Возвращает 2D-положение этого узла — используется для интерфейса.

Результат — `` FVector2D ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetPosition ``

## `` RigVMNode:GetPreviousFName ``

Возвращает название узла до переименования

Результат — `` FName ``.

Категория — RigVMNode.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetPreviousFName ``

## `` RigVMNode:GetRootGraph ``

Возвращает граф верхнего / корневого уровня для этого узла

Результат — `` URigVMGraph* ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetRootGraph ``

## `` RigVMNode:GetSecondAggregatePin ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMPin* ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetSecondAggregatePin ``

## `` RigVMNode:GetSize ``

Возвращает 2D-размер этого узла — используется для интерфейса.

Результат — `` FVector2D ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetSize ``

## `` RigVMNode:GetSubPinCategories ``

Возвращает все определяемые пользователем категории заданной родительской категории

Результат — `` TArray<FString> ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCategory `` | `` FString `` | const | — |
| `` bOnlyExisting `` | `` bool `` | — | `` false `` |
| `` bRecursive `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMNode:GetSubPinCategories ``

## `` RigVMNode:GetSupportedWorkflows ``

Возвращает все поддерживаемые рабочие процессы узла

Результат — `` TArray<FRigVMUserWorkflow> ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InType `` | `` ERigVMUserWorkflowType `` | — | — |
| `` InSubject `` | `` UObject* `` | const | — |

`` /Script/RigVMDeveloper.RigVMNode:GetSupportedWorkflows ``

## `` RigVMNode:GetToolTipText ``

Возвращает подсказку этого узла

Результат — `` FText ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetToolTipText ``

## `` RigVMNode:GetTraitPins ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:GetTraitPins ``

## `` RigVMNode:HasBreakpoint ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:HasBreakpoint ``

## `` RigVMNode:HasEarlyExitMarker ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:HasEarlyExitMarker ``

## `` RigVMNode:HasIOPin ``

Возвращает значение true, если узел содержит любые контакты ввода-вывода

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:HasIOPin ``

## `` RigVMNode:HasInputPin ``

Возвращает значение true, если узел содержит любые входные контакты

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIncludeIO `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMNode:HasInputPin ``

## `` RigVMNode:HasLazyPin ``

Возвращает значение true, если узел содержит любые контакты пассивного расчёта

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bOnlyConsiderPinsWithLinks `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMNode:HasLazyPin ``

## `` RigVMNode:HasOrphanedPins ``

Возвращает значение true, если узел содержит несвязанные контакты — это приводит к ошибке компилятора

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:HasOrphanedPins ``

## `` RigVMNode:HasOutputPin ``

Возвращает значение true, если узел содержит любые выходные контакты

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIncludeIO `` | `` bool `` | — | `` true `` |

`` /Script/RigVMDeveloper.RigVMNode:HasOutputPin ``

## `` RigVMNode:HasPinOfDirection ``

Возвращает true, если узел содержит любые контакты в предоставленном направлении

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDirection `` | `` ERigVMPinDirection `` | — | — |

`` /Script/RigVMDeveloper.RigVMNode:HasPinOfDirection ``

## `` RigVMNode:IsAggregate ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsAggregate ``

## `` RigVMNode:IsControlFlowNode ``

вернуть значение true, если этот узел является узлом управления потоком

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsControlFlowNode ``

## `` RigVMNode:IsDefinedAsConstant ``

Возвращает true, если узел определён как неизменяемый

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsDefinedAsConstant ``

## `` RigVMNode:IsDefinedAsVarying ``

Возвращает true, если узел определён как изменяющийся

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsDefinedAsVarying ``

## `` RigVMNode:IsEvent ``

Возвращает значение true, если этот узел является началом области

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsEvent ``

## `` RigVMNode:IsExcludedByEarlyExit ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsExcludedByEarlyExit ``

## `` RigVMNode:IsHighlighted ``

Возвращает true, если этот узел должен быть выделен.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsHighlighted ``

## `` RigVMNode:IsInjected ``

Возвращает true, если это внедрённый узел.
Внедрённые узлы управляются контактами и не отображаются для пользователя.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsInjected ``

## `` RigVMNode:IsInputAggregate ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsInputAggregate ``

## `` RigVMNode:IsLinkedTo ``

Возвращает значение true, если этот узел связан с другим
заданным узлом через любой из контактов узла.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` URigVMNode* `` | — | — |

`` /Script/RigVMDeveloper.RigVMNode:IsLinkedTo ``

## `` RigVMNode:IsLoopNode ``

вернуть значение true, если этот узел является узлом петли

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsLoopNode ``

## `` RigVMNode:IsMutable ``

Возвращает значение true, если этот узел имеет побочные эффекты или
внутреннее состояние.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsMutable ``

## `` RigVMNode:IsPinCategoryExpanded ``

Возвращает все контакты для заданной категории

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCategory `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMNode:IsPinCategoryExpanded ``

## `` RigVMNode:IsPure ``

Возвращает значение true, если этот узел не имеет побочных эффектов или
внутреннего состояния.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsPure ``

## `` RigVMNode:IsSelected ``

Возвращает значение true, если этот узел сейчас выбран.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsSelected ``

## `` RigVMNode:IsTraitPin ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |

`` /Script/RigVMDeveloper.RigVMNode:IsTraitPin ``

## `` RigVMNode:IsVisibleInUI ``

Возвращает "true", если этот элемент должен быть видимым в интерфейсе

Результат — `` bool ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMNode:IsVisibleInUI ``

## `` RigVMNode:SetExecutionIsHaltedAtThisNode ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVMNode.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bValue `` | `` bool `` | const | — |

`` /Script/RigVMDeveloper.RigVMNode:SetExecutionIsHaltedAtThisNode ``

## `` RigVMNode:SetHasBreakpoint ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVMNode.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bValue `` | `` bool `` | const | — |

`` /Script/RigVMDeveloper.RigVMNode:SetHasBreakpoint ``

## `` RigVMNode:SetHasEarlyExitMarker ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bValue `` | `` bool `` | const | — |

`` /Script/RigVMDeveloper.RigVMNode:SetHasEarlyExitMarker ``

## `` RigVMNode:SetIsExcludedByEarlyExit ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVMNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsExcluded `` | `` bool `` | — | — |

`` /Script/RigVMDeveloper.RigVMNode:SetIsExcludedByEarlyExit ``

## `` RigVMParameterNode:GetCPPType ``

Возвращает тип данных C++ параметра

Результат — `` FString ``.

Категория — RigVMParameterNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMParameterNode:GetCPPType ``

## `` RigVMParameterNode:GetCPPTypeObject ``

Возвращает структуру типа данных C++ параметра (или nullptr)

Результат — `` UObject* ``.

Категория — RigVMParameterNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMParameterNode:GetCPPTypeObject ``

## `` RigVMParameterNode:GetDefaultValue ``

Значение параметра по умолчанию в виде строки

Результат — `` FString ``.

Категория — RigVMParameterNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMParameterNode:GetDefaultValue ``

## `` RigVMParameterNode:GetParameterDescription ``

Возвращает описание параметра этого узла параметра

Результат — `` FRigVMGraphParameterDescription ``.

Категория — RigVMParameterNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMParameterNode:GetParameterDescription ``

## `` RigVMParameterNode:GetParameterName ``

Возвращает название параметра

Результат — `` FName ``.

Категория — RigVMParameterNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMParameterNode:GetParameterName ``

## `` RigVMParameterNode:IsInput ``

Возвращает значение true, если этот узел является вводом

Результат — `` bool ``.

Категория — RigVMParameterNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMParameterNode:IsInput ``

## `` RigVMPin:CanProvideDefaultValue ``

Возвращает значение true, если контакт может предоставить значение по умолчанию

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:CanProvideDefaultValue ``

## `` RigVMPin:ContainsWildCardSubPin ``

Возвращает значение true, если любой из вложенных контактов является подстановочным символом

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:ContainsWildCardSubPin ``

## `` RigVMPin:FindLinkForPin ``

Возвращает связь, представляющую соединение
между этим контактом и InOtherPin. Если контакты не подключены,
возвращается nullptr.

Результат — `` URigVMLink* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOtherPin `` | `` URigVMPin* `` | const | — |

`` /Script/RigVMDeveloper.RigVMPin:FindLinkForPin ``

## `` RigVMPin:FindSubPin ``

Возвращает SubPin с учётом имени / пути, либо nullptr.

Результат — `` URigVMPin* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinPath `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMPin:FindSubPin ``

## `` RigVMPin:GetAbsolutePinIndex ``

Возвращает абсолютный индекс контакта в пределах узла / родительского контакта

Результат — `` int32 ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetAbsolutePinIndex ``

## `` RigVMPin:GetAllSubPinsRecursively ``

Возвращает все контакты SubPin этого контакта, включая подчинённые контакты SubPin

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetAllSubPinsRecursively ``

## `` RigVMPin:GetArrayElementCppType ``

Возвращает C++ тип данных C++ элемента в массиве контактов

Результат — `` FString ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetArrayElementCppType ``

## `` RigVMPin:GetArraySize ``

Возвращает количество элементов в контакте массива

Результат — `` int32 ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetArraySize ``

## `` RigVMPin:GetCPPType ``

Возвращает тип данных C++ контакта

Результат — `` FString ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetCPPType ``

## `` RigVMPin:GetCPPTypeObject ``

Возвращает структуру типа данных контакта
или nullptr.

Результат — `` UObject* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetCPPTypeObject ``

## `` RigVMPin:GetCategory ``

Возвращает категорию на контакт. Эта категория актуальна только для пользовательского интерфейса и используется
для упорядочивания контактов в пользовательском интерфейсе узла и на панели сведений.

Результат — `` FString ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetCategory ``

## `` RigVMPin:GetCustomWidgetName ``

Возвращает имя настраиваемого виджета, который используется
для редактирования контакта.

Результат — `` FName ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetCustomWidgetName ``

## `` RigVMPin:GetDefaultValue ``

Возвращает значение контакта по умолчанию в виде строки.
Обратите внимание, что это значение вычисляется на основе подконтактов контакта.
Так, например, для контакта с типом FVector
значение по умолчанию фактически состоит из
значений по умолчанию для подконтактов по осям X, Y и Z.

Результат — `` FString ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetDefaultValue ``

## `` RigVMPin:GetDefaultValueType ``

Возвращает значение true, если контакт может предоставить значение по умолчанию

Результат — `` ERigVMPinDefaultValueType ``.

Категория — RigVMPin.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetDefaultValueType ``

## `` RigVMPin:GetDirection ``

Возвращает направление контакта

Результат — `` ERigVMPinDirection ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetDirection ``

## `` RigVMPin:GetDisplayName ``

Возвращает метку экрана контакта

Результат — `` FName ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetDisplayName ``

## `` RigVMPin:GetEnum ``

Возвращает перечисление типов данных для контакта
или nullptr.

Результат — `` UEnum* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetEnum ``

## `` RigVMPin:GetGraph ``

Возвращает блок-схему этого контакта.

Результат — `` URigVMGraph* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetGraph ``

## `` RigVMPin:GetIndexInCategory ``

Возвращает индекс внутри категории на контакте. Эта категория актуальна только для пользовательского интерфейса и используется
для упорядочивания контактов в пользовательском интерфейсе узла и на панели сведений.

Результат — `` int32 ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetIndexInCategory ``

## `` RigVMPin:GetLinkedSourcePins ``

Возвращает все привязанные исходные контакты,
используя этот контакт в качестве цели.

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bRecursive `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMPin:GetLinkedSourcePins ``

## `` RigVMPin:GetLinkedTargetPins ``

Возвращает все привязанные целевые контакты,
используя этот контакт в качестве источника.

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bRecursive `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMPin:GetLinkedTargetPins ``

## `` RigVMPin:GetLinks ``

Возвращает все ссылки, привязанные к этому контакту.

Результат — `` TArray<URigVMLink*> ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetLinks ``

## `` RigVMPin:GetMetaData ``

Возвращает ключевые метаданные, связанные с этим контактом, если они есть

Результат — `` FString ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FName `` | — | — |

`` /Script/RigVMDeveloper.RigVMPin:GetMetaData ``

## `` RigVMPin:GetNode ``

Возвращает узел этого контакта.

Результат — `` URigVMNode* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetNode ``

## `` RigVMPin:GetOriginalDefaultValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetOriginalDefaultValue ``

## `` RigVMPin:GetOriginalPinFromInjectedNode ``

Возвращает исходный контакт для контакта на внедрённом
узле. Можно использовать для определения того,
куда должна вести ссылка в интерфейсе

Результат — `` URigVMPin* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetOriginalPinFromInjectedNode ``

## `` RigVMPin:GetParentPin ``

Возвращает родительский контакт - или nullptr, если контакт
находится сразу под узлом.

Результат — `` URigVMPin* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetParentPin ``

## `` RigVMPin:GetParentScriptStruct ``

Возвращает родительскую структуру типа данных контакта

Результат — `` UScriptStruct* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FallbackNode `` | `` URigVMUnitNode* `` | const | — |

`` /Script/RigVMDeveloper.RigVMPin:GetParentScriptStruct ``

## `` RigVMPin:GetPinForLink ``

Возвращает контакт, который будет использоваться для ссылки.
Может отличаться от фактического контакта, поскольку
он может содержать внедрённые узлы.

Результат — `` URigVMPin* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetPinForLink ``

## `` RigVMPin:GetPinIndex ``

Возвращает абсолютный индекс контакта в пределах узла / родительского контакта

Результат — `` int32 ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetPinIndex ``

## `` RigVMPin:GetPinPath ``

Возвращает . отдельный путь, содержащий все названия контакта и его владельцев,
сюда входит название узла, например, "Node.Color.R"

Результат — `` FString ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bUseNodePath `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMPin:GetPinPath ``

## `` RigVMPin:GetRootPin ``

Возвращает самый верхний родительский контакт, например,
для "Node.Transform.Translation.X" возвращает
контакт для "Node.Transform".

Результат — `` URigVMPin* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetRootPin ``

## `` RigVMPin:GetScriptStruct ``

Возвращает структуру типа данных контакта
или nullptr.

Результат — `` UScriptStruct* ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetScriptStruct ``

## `` RigVMPin:GetSegmentPath ``

Возвращает разделённый точками путь, содержащий все названия контакта в пределах его
владельца или хранилища в основной памяти. Обычно используется для создания указателя смещения
в памяти (FRigVMRegisterOffset).
Например, для PinPath, такого как "Node.Transform.Translation.X",
соответствующий элемент SegmentPath — "Translation.X", поскольку преобразование
является хранилищем или памятью.

Результат — `` FString ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIncludeRootPin `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMPin:GetSegmentPath ``

## `` RigVMPin:GetSourceLinks ``

Возвращает все исходные контакты,
используя этот контакт в качестве цели.

Результат — `` TArray<URigVMLink*> ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bRecursive `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMPin:GetSourceLinks ``

## `` RigVMPin:GetSubPinPath ``

Возвращает точку отделённый путь, содержащий все имена контакта и его владельцев,
до момента попадания нами по предоставленному родительскому контакту.

Результат — `` FString ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParentPin `` | `` URigVMPin* `` | const | — |
| `` bIncludeParentPinName `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMPin:GetSubPinPath ``

## `` RigVMPin:GetSubPins ``

Возвращает все контакты SubPin этого контакта.

Результат — `` TArray<URigVMPin*> ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetSubPins ``

## `` RigVMPin:GetTargetLinks ``

Возвращает все целевые ссылки,
используя этот контакт в качестве источника.

Результат — `` TArray<URigVMLink*> ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bRecursive `` | `` bool `` | — | `` false `` |

`` /Script/RigVMDeveloper.RigVMPin:GetTargetLinks ``

## `` RigVMPin:GetToolTipText ``

Возвращает всплывающую подсказку этого контакта

Результат — `` FText ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:GetToolTipText ``

## `` RigVMPin:HasDefaultValueOverride ``

Возвращает true, если значение по умолчанию было изменено пользователем

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:HasDefaultValueOverride ``

## `` RigVMPin:HasMetaData ``

Возвращает информацию о том, существуют ли ключевые метаданные, связанные с этим контактом (может ничего не содержать)

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FName `` | — | — |

`` /Script/RigVMDeveloper.RigVMPin:HasMetaData ``

## `` RigVMPin:HasOriginalDefaultValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:HasOriginalDefaultValue ``

## `` RigVMPin:HasUserProvidedDefaultValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:HasUserProvidedDefaultValue ``

## `` RigVMPin:IsArray ``

Возвращает значение true, если тип данных контакта является массивом

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsArray ``

## `` RigVMPin:IsArrayElement ``

Возвращает значение true, если контакт является SubPin в пределах массива

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsArrayElement ``

## `` RigVMPin:IsDefinedAsConstant ``

Возвращает "true", если контакт определён как постоянное / литеральное значение

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsDefinedAsConstant ``

## `` RigVMPin:IsDefinedAsInputVariable ``

Возвращает true, если контакт определён как входная переменная

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsDefinedAsInputVariable ``

## `` RigVMPin:IsDynamicArray ``

Возвращает значение true, если этот контакт представляет собой динамический массив

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsDynamicArray ``

## `` RigVMPin:IsEnum ``

Возвращает значение true, если тип данных контакта является перечислением

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsEnum ``

## `` RigVMPin:IsExecuteContext ``

Возвращает значение true, если тип данных С++ является контекстом выполнения

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsExecuteContext ``

## `` RigVMPin:IsExpanded ``

Возвращает значение true, если контакт является расширенным в настоящее время

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsExpanded ``

## `` RigVMPin:IsFixedSizeArray ``

Возвращает значение true, если этот контакт представляет собой массив, который должен отображаться только как элементы

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsFixedSizeArray ``

## `` RigVMPin:IsInterface ``

Возвращает значение true, если тип данных контакта является интерфейсом

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsInterface ``

## `` RigVMPin:IsLazy ``

Возвращает значение true, если значение этого контакта может выполняться пассивно

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsLazy ``

## `` RigVMPin:IsLinkedTo ``

Возвращает значение true, если этот контакт привязан к другому контакту

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPin `` | `` URigVMPin* `` | const | — |

`` /Script/RigVMDeveloper.RigVMPin:IsLinkedTo ``

## `` RigVMPin:IsReferenceCountedContainer ``

Возвращает значение true, если этот тип данных является ссылочным и подсчитанным

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsReferenceCountedContainer ``

## `` RigVMPin:IsRootPin ``

Возвращает значение true, если этот контакт является корневым контактом

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsRootPin ``

## `` RigVMPin:IsStringType ``

Возвращает значение true, если тип данных С++ — FString или FName

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsStringType ``

## `` RigVMPin:IsStruct ``

Возвращает значение true, если тип данных контакта является структурой

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsStruct ``

## `` RigVMPin:IsStructMember ``

Возвращает значение true, если контакт является SubPin в пределах структуры

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsStructMember ``

## `` RigVMPin:IsTraitPin ``

Возвращает значение true, если этот контакт представляет собой свойство

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsTraitPin ``

## `` RigVMPin:IsUObject ``

Возвращает значение true, если типом данных контакта является uobject

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsUObject ``

## `` RigVMPin:IsValidDefaultValue ``

Возвращает true, если предоставленное значение по умолчанию является действительным.

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` FString `` | — | — |

`` /Script/RigVMDeveloper.RigVMPin:IsValidDefaultValue ``

## `` RigVMPin:IsWildCard ``

Возвращает true, если тип данных С++ неизвестен

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:IsWildCard ``

## `` RigVMPin:RequiresWatch ``

Возвращает значение true, если необходимо следить за контактом

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bCheckExposedPinChain `` | `` bool `` | const | `` false `` |

`` /Script/RigVMDeveloper.RigVMPin:RequiresWatch ``

## `` RigVMPin:ShouldHideSubPins ``

Возвращает значение true, если подконтакты этого контакта должны быть скрыты в интерфейсе

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:ShouldHideSubPins ``

## `` RigVMPin:ShouldOnlyShowSubPins ``

Возвращает значение true, если этот контакт представляет собой массив, который должен отображаться только как элементы

Результат — `` bool ``.

Категория — RigVMPin.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMPin:ShouldOnlyShowSubPins ``

## `` RigVMTemplateNode:GetNotation ``

Возвращает нотацию узла

Результат — `` FName ``.

Категория — Template.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMTemplateNode:GetNotation ``

## `` RigVMTemplateNode:GetScriptStruct ``

Возвращает UStruct для этого узла единицы
(структура, декларирующая RIGVM_METHOD)

Результат — `` UScriptStruct* ``.

Категория — RigVMUnitNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMTemplateNode:GetScriptStruct ``

## `` RigVMTemplateNode:IsFullyUnresolved ``

возвращает значение true, если шаблон полностью не преобразован

Результат — `` bool ``.

Категория — Template.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMTemplateNode:IsFullyUnresolved ``

## `` RigVMTemplateNode:IsResolved ``

возвращает "true", если узел шаблона преобразован

Результат — `` bool ``.

Категория — Template.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMTemplateNode:IsResolved ``

## `` RigVMTemplateNode:IsSingleton ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Template.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMTemplateNode:IsSingleton ``

## `` RigVMUnitNode:GetMethodName ``

Возвращает название задекларированного RIGVM_METHOD

Результат — `` FName ``.

Категория — RigVMUnitNode.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMUnitNode:GetMethodName ``

## `` RigVMUnitNode:GetStructDefaultValue ``

Возвращает значение по умолчанию для структуры в виде текста

Результат — `` FString ``.

Категория — RigVMUnitNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMUnitNode:GetStructDefaultValue ``

## `` RigVMUserWorkflowProvider__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigVMUserWorkflow> ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSubject `` | `` UObject* `` | const | — |

`` /Script/RigVMDeveloper.RigVMUserWorkflowProvider__DelegateSignature ``

## `` RigVMUserWorkflowRegistry:Get ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMUserWorkflowRegistry* ``.

Категория — FRigVMUserWorkflowRegistry.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/RigVMDeveloper.RigVMUserWorkflowRegistry:Get ``

## `` RigVMUserWorkflowRegistry:GetWorkflows ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigVMUserWorkflow> ``.

Категория — FRigVMUserWorkflowRegistry.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InType `` | `` ERigVMUserWorkflowType `` | — | — |
| `` InStruct `` | `` UScriptStruct* `` | const | — |
| `` InSubject `` | `` UObject* `` | const | — |

`` /Script/RigVMDeveloper.RigVMUserWorkflowRegistry:GetWorkflows ``

## `` RigVMUserWorkflowRegistry:RegisterProvider ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — FRigVMUserWorkflowRegistry.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` UScriptStruct* `` | const | — |
| `` InProvider `` | `` FRigVMUserWorkflowProvider `` | — | — |

`` /Script/RigVMDeveloper.RigVMUserWorkflowRegistry:RegisterProvider ``

## `` RigVMUserWorkflowRegistry:RegisterProviderForFunction ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — FRigVMUserWorkflowRegistry.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunctionNotation `` | `` FString `` | const | — |
| `` InProvider `` | `` FRigVMUserWorkflowProvider `` | — | — |

`` /Script/RigVMDeveloper.RigVMUserWorkflowRegistry:RegisterProviderForFunction ``

## `` RigVMUserWorkflowRegistry:UnregisterProvider ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — FRigVMUserWorkflowRegistry.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InHandle `` | `` int32 `` | — | — |

`` /Script/RigVMDeveloper.RigVMUserWorkflowRegistry:UnregisterProvider ``

## `` RigVMVariableNode:GetCPPType ``

Возвращает тип данных C++ переменной

Результат — `` FString ``.

Категория — RigVMVariableNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMVariableNode:GetCPPType ``

## `` RigVMVariableNode:GetCPPTypeObject ``

Возвращает структуру типа данных C++ переменной (или nullptr)

Результат — `` UObject* ``.

Категория — RigVMVariableNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMVariableNode:GetCPPTypeObject ``

## `` RigVMVariableNode:GetDefaultValue ``

Возвращает значение переменной по умолчанию в виде строки

Результат — `` FString ``.

Категория — RigVMVariableNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMVariableNode:GetDefaultValue ``

## `` RigVMVariableNode:GetVariableDescription ``

Возвращает описание переменной этого узла переменной

Результат — `` FRigVMGraphVariableDescription ``.

Категория — RigVMVariableNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMVariableNode:GetVariableDescription ``

## `` RigVMVariableNode:GetVariableName ``

Возвращает имя переменной

Результат — `` FName ``.

Категория — RigVMVariableNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMVariableNode:GetVariableName ``

## `` RigVMVariableNode:IsExternalVariable ``

Возвращает "true", если эта переменная является внешней

Результат — `` bool ``.

Категория — RigVMVariableNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMVariableNode:IsExternalVariable ``

## `` RigVMVariableNode:IsGetter ``

Возвращает "true", если этот узел является методом получения переменной

Результат — `` bool ``.

Категория — RigVMVariableNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMVariableNode:IsGetter ``

## `` RigVMVariableNode:IsInputArgument ``

Возвращает "true", если эта переменная является аргументом ввода

Результат — `` bool ``.

Категория — RigVMVariableNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMVariableNode:IsInputArgument ``

## `` RigVMVariableNode:IsInputVariable ``

Возвращает true, если эта переменная относится к входной переменной

Результат — `` bool ``.

Категория — RigVMVariableNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMVariableNode:IsInputVariable ``

## `` RigVMVariableNode:IsLocalVariable ``

Возвращает "true", если эта переменная является локальной

Результат — `` bool ``.

Категория — RigVMVariableNode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMDeveloper.RigVMVariableNode:IsLocalVariable ``

