# RigVMEditor

[Все модули](README.md)

## `` RigVMAssetDataFilterDynamic__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetData `` | `` FAssetData `` | — | — |

`` /Script/RigVMEditor.RigVMAssetDataFilterDynamic__DelegateSignature ``

## `` RigVMBlueprintFilterDynamic__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` URigVMBlueprint* `` | const | — |
| `` LogDuringLoad `` | `` TArray<FRigVMBlueprintLoadLogEntry> `` | — | — |

`` /Script/RigVMEditor.RigVMBlueprintFilterDynamic__DelegateSignature ``

## `` RigVMEditorBlueprintLibrary:GetAssetsWithFilter_ForBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FAssetData> ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<URigVMBlueprint> `` | — | — |
| `` InAssetDataFilter `` | `` FRigVMAssetDataFilterDynamic `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:GetAssetsWithFilter_ForBlueprint ``

## `` RigVMEditorBlueprintLibrary:GetController ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMController* ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` URigVMBlueprint* `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:GetController ``

## `` RigVMEditorBlueprintLibrary:GetModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigVMGraph* ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` URigVMBlueprint* `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:GetModel ``

## `` RigVMEditorBlueprintLibrary:LoadAssets ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMBlueprint*> ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:LoadAssets ``

## `` RigVMEditorBlueprintLibrary:LoadAssetsByClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMBlueprint*> ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<URigVMBlueprint> `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:LoadAssetsByClass ``

## `` RigVMEditorBlueprintLibrary:LoadAssetsWithAssetDataAndBlueprintFilters_ForBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMBlueprint*> ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<URigVMBlueprint> `` | — | — |
| `` InAssetDataFilter `` | `` FRigVMAssetDataFilterDynamic `` | — | — |
| `` InBlueprintFilter `` | `` FRigVMBlueprintFilterDynamic `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:LoadAssetsWithAssetDataAndBlueprintFilters_ForBlueprint ``

## `` RigVMEditorBlueprintLibrary:LoadAssetsWithAssetDataAndNodeFilters_ForBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMBlueprint*> ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<URigVMBlueprint> `` | — | — |
| `` InAssetDataFilter `` | `` FRigVMAssetDataFilterDynamic `` | — | — |
| `` InNodeFilter `` | `` FRigVMNodeFilterDynamic `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:LoadAssetsWithAssetDataAndNodeFilters_ForBlueprint ``

## `` RigVMEditorBlueprintLibrary:LoadAssetsWithAssetDataFilter_ForBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMBlueprint*> ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<URigVMBlueprint> `` | — | — |
| `` InAssetDataFilter `` | `` FRigVMAssetDataFilterDynamic `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:LoadAssetsWithAssetDataFilter_ForBlueprint ``

## `` RigVMEditorBlueprintLibrary:LoadAssetsWithBlueprintFilter_ForBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMBlueprint*> ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<URigVMBlueprint> `` | — | — |
| `` InBlueprintFilter `` | `` FRigVMBlueprintFilterDynamic `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:LoadAssetsWithBlueprintFilter_ForBlueprint ``

## `` RigVMEditorBlueprintLibrary:LoadAssetsWithNodeFilter_ForBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URigVMBlueprint*> ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<URigVMBlueprint> `` | — | — |
| `` InNodeFilter `` | `` FRigVMNodeFilterDynamic `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:LoadAssetsWithNodeFilter_ForBlueprint ``

## `` RigVMEditorBlueprintLibrary:RecompileVM ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` URigVMBlueprint* `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:RecompileVM ``

## `` RigVMEditorBlueprintLibrary:RecompileVMIfRequired ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` URigVMBlueprint* `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:RecompileVMIfRequired ``

## `` RigVMEditorBlueprintLibrary:RenderRigVMSubjectToPNG ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InUnitOrDispatchStructOrLibraryNode `` | `` UObject* `` | — | — |
| `` OutFileName `` | `` FString `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:RenderRigVMSubjectToPNG ``

## `` RigVMEditorBlueprintLibrary:RenderRigVMTemplateToPNG ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTemplateNotation `` | `` FName `` | — | — |
| `` OutFileName `` | `` FString `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:RenderRigVMTemplateToPNG ``

## `` RigVMEditorBlueprintLibrary:RequestAutoVMRecompilation ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RigVM Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` URigVMBlueprint* `` | — | — |

`` /Script/RigVMEditor.RigVMEditorBlueprintLibrary:RequestAutoVMRecompilation ``

## `` RigVMEditorMenuContext:GetGraphMenuContext ``

Возвращает контекст для контекстного меню узла графа

Результат — `` FRigVMEditorGraphMenuContext ``.

Категория — RigVMEditor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/RigVMEditor.RigVMEditorMenuContext:GetGraphMenuContext ``

## `` RigVMEditorMenuContext:GetRigVMAssetInterface ``

В метаданных движка назначение этой функции не описано.

Результат — `` TScriptInterface<IRigVMEditorAssetInterface> ``.

Категория — RigVMEditor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMEditor.RigVMEditorMenuContext:GetRigVMAssetInterface ``

## `` RigVMEditorMenuContext:GetRigVMBlueprint ``

Получить схему RigVm, редактируемую в настоящий момент

Результат — `` URigVMBlueprint* ``.

Категория — RigVMEditor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMEditor.RigVMEditorMenuContext:GetRigVMBlueprint ``

## `` RigVMEditorMenuContext:GetRigVMHost ``

Получить активный экземпляр хоста RigVM в окне просмотра

Результат — `` URigVMHost* ``.

Категория — RigVMEditor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMEditor.RigVMEditorMenuContext:GetRigVMHost ``

## `` RigVMEditorMenuContext:IsAltDown ``

Возвращает true, если нажата любая клавиша Alt

Результат — `` bool ``.

Категория — RigVMEditor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/RigVMEditor.RigVMEditorMenuContext:IsAltDown ``

## `` RigVMNodeFilterDynamic__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Blueprint `` | `` URigVMBlueprint* `` | const | — |
| `` Node `` | `` URigVMNode* `` | const | — |

`` /Script/RigVMEditor.RigVMNodeFilterDynamic__DelegateSignature ``

