# DataflowEngine

[Все модули](README.md)

## `` DataflowBlueprintLibrary:EvaluateDataflow ``

s
Вычислить поток данных для определённого ресурса
При этом будут вычислены все конечные узлы и при необходимости сгенерированы все зависимые ресурсы
Это синхронная операция, поэтому большой поток данных может на некоторое время заблокировать игровой поток при вызове
@param Dataflow Ресурс потока данных для вычисления
@param AssetToUpdate Ресурс для обновления из потока данных (если для этого типа ресурса существует конечный узел)
@return true, если вычисление выполнено без ошибок

Результат — `` bool ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Dataflow `` | `` UDataflow* `` | — | — |
| `` AssetToUpdate `` | `` UObject* `` | — | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:EvaluateDataflow ``

## `` DataflowBlueprintLibrary:EvaluateTerminalNodeByName ``

Найти определённый конечный узел по названию и рассчитать его с помощью конкретного объекта UObject

Результат — `` void ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Dataflow `` | `` UDataflow* `` | — | — |
| `` TerminalNodeName `` | `` FName `` | — | — |
| `` ResultAsset `` | `` UObject* `` | — | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:EvaluateTerminalNodeByName ``

## `` DataflowBlueprintLibrary:GetDataflowVariableList ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FDataflowVariable> ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:GetDataflowVariableList ``

## `` DataflowBlueprintLibrary:OverrideDataflowVariableBool ``

Переопределить переменную логики в потоке данных для определённого ресурса
@return Возвращает true, если переопределение выполнено успешно

Результат — `` bool ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` VariableName `` | `` FName `` | — | — |
| `` VariableValue `` | `` bool `` | — | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:OverrideDataflowVariableBool ``

## `` DataflowBlueprintLibrary:OverrideDataflowVariableBoolArray ``

Переопределить переменную массива логики в потоке данных для определённого ресурса
@return Возвращает true, если переопределение выполнено успешно

Результат — `` bool ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` VariableName `` | `` FName `` | — | — |
| `` VariableArrayValue `` | `` TArray<bool> `` | out, reference, const | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:OverrideDataflowVariableBoolArray ``

## `` DataflowBlueprintLibrary:OverrideDataflowVariableFloat ``

Переопределить переменную числа с плавающей запятой в потоке данных для определённого ресурса
@return Возвращает true, если переопределение выполнено успешно

Результат — `` bool ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` VariableName `` | `` FName `` | — | — |
| `` VariableValue `` | `` float `` | — | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:OverrideDataflowVariableFloat ``

## `` DataflowBlueprintLibrary:OverrideDataflowVariableFloatArray ``

Переопределить переменную массива чисел с плавающей запятой в потоке данных для определённого ресурса
@return Возвращает true, если переопределение выполнено успешно

Результат — `` bool ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` VariableName `` | `` FName `` | — | — |
| `` VariableArrayValue `` | `` TArray<float> `` | out, reference, const | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:OverrideDataflowVariableFloatArray ``

## `` DataflowBlueprintLibrary:OverrideDataflowVariableInt ``

Переопределить переменную целого числа в потоке данных для определённого ресурса
@return Возвращает true, если переопределение выполнено успешно

Результат — `` bool ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` VariableName `` | `` FName `` | — | — |
| `` VariableValue `` | `` int64 `` | — | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:OverrideDataflowVariableInt ``

## `` DataflowBlueprintLibrary:OverrideDataflowVariableIntArray ``

Переопределить переменную массива целых чисел в потоке данных для определённого ресурса
@return Возвращает true, если переопределение выполнено успешно

Результат — `` bool ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` VariableName `` | `` FName `` | — | — |
| `` VariableArrayValue `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:OverrideDataflowVariableIntArray ``

## `` DataflowBlueprintLibrary:OverrideDataflowVariableObject ``

Переопределить переменную объекта Unreal в потоке данных для определённого ресурса
@return Возвращает true, если переопределение выполнено успешно

Результат — `` bool ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` VariableName `` | `` FName `` | — | — |
| `` VariableValue `` | `` UObject* `` | — | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:OverrideDataflowVariableObject ``

## `` DataflowBlueprintLibrary:OverrideDataflowVariableObjectArray ``

Переопределить переменную массива объектов Unreal в потоке данных для определённого ресурса
@return Возвращает true, если переопределение выполнено успешно

Результат — `` bool ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` VariableName `` | `` FName `` | — | — |
| `` VariableArrayValue `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:OverrideDataflowVariableObjectArray ``

## `` DataflowBlueprintLibrary:RegenerateAssetFromDataflow ``

Повторно сгенерировать ресурс, используя соответствующий ему поток данных
@return Возвращает true, если ресурс повторно сгенерирован

Результат — `` bool ``.

Категория — Dataflow.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToRegenerate `` | `` UObject* `` | — | — |
| `` bRegenerateDependentAssets `` | `` bool `` | — | `` false `` |

`` /Script/DataflowEngine.DataflowBlueprintLibrary:RegenerateAssetFromDataflow ``

## `` DataflowSkeletalContent:ShouldFilterAnimation ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Protected, HasOutParms, EditorOnly, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/DataflowEngine.DataflowSkeletalContent:ShouldFilterAnimation ``

