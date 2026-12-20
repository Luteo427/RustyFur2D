# DataflowEditor

[Все модули](README.md)

## `` DataflowEditorBlueprintLibrary:AddDataflowFromClipboardContent ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — DataflowEditor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Dataflow `` | `` UDataflow* `` | — | — |
| `` ClipboardContent `` | `` FString `` | — | — |
| `` Location `` | `` FVector2D `` | — | — |

`` /Script/DataflowEditor.DataflowEditorBlueprintLibrary:AddDataflowFromClipboardContent ``

## `` DataflowEditorBlueprintLibrary:AddDataflowNode ``

Добавить заданный узел, вернуть название узла

Результат — `` FName ``.

Категория — DataflowEditor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Dataflow `` | `` UDataflow* `` | — | — |
| `` NodeTypeName `` | `` FName `` | — | — |
| `` BaseName `` | `` FName `` | — | — |
| `` Location `` | `` FVector2D `` | — | — |

`` /Script/DataflowEditor.DataflowEditorBlueprintLibrary:AddDataflowNode ``

## `` DataflowEditorBlueprintLibrary:ConnectDataflowNodes ``

Подсоединить выход одного узла к входу другого

Результат — `` bool ``.

Категория — DataflowEditor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Dataflow `` | `` UDataflow* `` | — | — |
| `` FromNodeName `` | `` FName `` | — | — |
| `` OutputName `` | `` FName `` | — | — |
| `` ToNodeName `` | `` FName `` | — | — |
| `` InputName `` | `` FName `` | — | — |

`` /Script/DataflowEditor.DataflowEditorBlueprintLibrary:ConnectDataflowNodes ``

## `` DataflowEditorBlueprintLibrary:SetDataflowNodeProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — DataflowEditor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Dataflow `` | `` UDataflow* `` | — | — |
| `` NodeName `` | `` FName `` | — | — |
| `` PropertyName `` | `` FName `` | — | — |
| `` Propertyvalue `` | `` FString `` | — | — |

`` /Script/DataflowEditor.DataflowEditorBlueprintLibrary:SetDataflowNodeProperty ``

## `` DataflowEditorMeshWeightMapPaintToolActions:ClearAll ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/DataflowEditor.DataflowEditorMeshWeightMapPaintToolActions:ClearAll ``

## `` DataflowEditorMeshWeightMapPaintToolActions:FloodFillCurrent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/DataflowEditor.DataflowEditorMeshWeightMapPaintToolActions:FloodFillCurrent ``

## `` DataflowEditorMeshWeightMapPaintToolActions:InvertCurrent ``

Инвертировать значения в диапазоне [0, 1] для выбранной геометрии, включая внутренние вершины

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/DataflowEditor.DataflowEditorMeshWeightMapPaintToolActions:InvertCurrent ``

## `` DataflowEditorMeshWeightMapPaintToolActions:InvertCurrentSurface ``

Инвертировать значения в диапазоне [0, 1] для выбранной поверхности

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/DataflowEditor.DataflowEditorMeshWeightMapPaintToolActions:InvertCurrentSurface ``

## `` DataflowSimulationSceneDescription:GenerateGeometryCache ``

Выполняет интерполяцию и сохраняет кэш геометрии из кэша Chaos

Результат — `` void ``.

Категория — Geometry Cache.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/DataflowEditor.DataflowSimulationSceneDescription:GenerateGeometryCache ``

## `` DataflowSimulationSceneDescription:NewGeometryCache ``

Создаёт файл кэша геометрии

Результат — `` void ``.

Категория — Geometry Cache.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/DataflowEditor.DataflowSimulationSceneDescription:NewGeometryCache ``

