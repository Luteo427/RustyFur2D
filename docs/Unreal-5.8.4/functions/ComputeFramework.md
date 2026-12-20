# ComputeFramework

[Все модули](README.md)

## `` ComputeGraphComponent:GetBindingObject ``

Получить объект привязки для ComputeGraph.

Результат — `` UObject* ``.

Категория — Compute.

Флаги — Native, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBindingIndex `` | `` int32 `` | — | — |

`` /Script/ComputeFramework.ComputeGraphComponent:GetBindingObject ``

## `` ComputeGraphComponent:InitializeProvider ``

Инициализировать объект Data Provider для ComputeGraph.

Результат — `` void ``.

Категория — Compute.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDataInterfaceIndex `` | `` int32 `` | — | — |
| `` InOutDataProvider `` | `` UObject* `` | — | — |

`` /Script/ComputeFramework.ComputeGraphComponent:InitializeProvider ``

## `` ComputeGraphComponent:QueueExecute ``

Поставить граф в очередь на выполнение при следующем обновлении отрисовки.

Результат — `` void ``.

Категория — Compute.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ComputeFramework.ComputeGraphComponent:QueueExecute ``

