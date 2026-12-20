# DataflowSimulation

[Все модули](README.md)

## `` DataflowSimulationActor:OnDataflowSimulationEnabledChanged ``

Вызывается на акторе предпросмотра при изменении состояния включения симуляции редактора Dataflow.

Результат — `` void ``.

Категория — Dataflow.

Флаги — Native, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSimulationEnabled `` | `` bool `` | const | — |

`` /Script/DataflowSimulation.DataflowSimulationActor:OnDataflowSimulationEnabledChanged ``

## `` DataflowSimulationActor:PostDataflowSimulationTick ``

Функция обратного вызова после симуляции, которую можно реализовать в C++ или схеме Blueprint.

Результат — `` void ``.

Категория — Dataflow.

Флаги — Native, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimulationTime `` | `` float `` | const | — |
| `` DeltaTime `` | `` float `` | const | — |

`` /Script/DataflowSimulation.DataflowSimulationActor:PostDataflowSimulationTick ``

## `` DataflowSimulationActor:PreDataflowSimulationTick ``

Функция обратного вызова до симуляции, которую можно реализовать в C++ или схеме Blueprint.

Результат — `` void ``.

Категория — Dataflow.

Флаги — Native, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimulationTime `` | `` float `` | const | — |
| `` DeltaTime `` | `` float `` | const | — |

`` /Script/DataflowSimulation.DataflowSimulationActor:PreDataflowSimulationTick ``

