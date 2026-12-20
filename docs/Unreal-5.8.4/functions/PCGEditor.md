# PCGEditor

[Все модули](README.md)

## `` PCGInteractiveToolSettings:GetDataInstanceNamesForGraph ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Флаги — Final, Native, Public, Const.

`` /Script/PCGEditor.PCGInteractiveToolSettings:GetDataInstanceNamesForGraph ``

## `` PCGInteractiveToolSettings:GetValidDataInstanceNamesForGraph ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Флаги — Final, Native, Public, Const.

`` /Script/PCGEditor.PCGInteractiveToolSettings:GetValidDataInstanceNamesForGraph ``

## `` PCGInteractiveToolSettings:GraphAssetFilter ``

Выбор графа для просмотра сведений о фильтре.

Результат — `` bool ``.

Флаги — Native, Public, HasOutParms, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/PCGEditor.PCGInteractiveToolSettings:GraphAssetFilter ``

## `` PCGInteractiveToolSettings:HasGeneratedPCGComponent ``

Возвращает значение true, если редактируемый компонент PCG уже создан этим инструментом.

Результат — `` bool ``.

Флаги — Final, Native, Public, Const.

`` /Script/PCGEditor.PCGInteractiveToolSettings:HasGeneratedPCGComponent ``

## `` PCGInteractiveToolSettings:HasSpawnedActor ``

Возвращает значение true, если редактируемый актор уже создан этим инструментом.

Результат — `` bool ``.

Флаги — Final, Native, Public, Const.

`` /Script/PCGEditor.PCGInteractiveToolSettings:HasSpawnedActor ``

## `` PCGLevelToAsset:BP_ExportWorld ``

Выполняет проверку синтаксиса мира и заполняет указанный ресурс даных. Реализовать в схеме для настраиваемой реализации генерации.

Результат — `` bool ``.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` PackageName `` | `` FString `` | — | — |
| `` Asset `` | `` UPCGDataAsset* `` | — | — |

`` /Script/PCGEditor.PCGLevelToAsset:BP_ExportWorld ``

## `` PCGLevelToAsset:GetWorld ``

В метаданных движка назначение этой функции не описано.

Результат — `` UWorld* ``.

Категория — PCG|IO.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCGEditor.PCGLevelToAsset:GetWorld ``

## `` PCGLevelToAsset:SetWorld ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|IO.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |

`` /Script/PCGEditor.PCGLevelToAsset:SetWorld ``

## `` PCGLevelToAsset:SetWorldObject ``

Устанавливает мир, экспортируемый из UObject. Объект WorldObject должен быть миром (типа World). Возвращает false, если объект не является миром или равен null.

Результат — `` bool ``.

Категория — PCG|IO.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldObject `` | `` UObject* `` | — | — |

`` /Script/PCGEditor.PCGLevelToAsset:SetWorldObject ``

## `` PCGWorldPartitionBuilderHelper:AddAssetToSubmitAllowList ``

Уведомить запущенный конструктор PCG о том, что этот ресурс может быть сохранён/отправлен как часть процесса, выполняемого конструктором, если он не сохранён

Результат — `` void ``.

Категория — PCG|Builder.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPath `` | `` TSoftObjectPtr<UObject> `` | out, reference, const | — |

`` /Script/PCGEditor.PCGWorldPartitionBuilderHelper:AddAssetToSubmitAllowList ``

