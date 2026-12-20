# GameplayDebugger

[Все модули](README.md)

## `` GameplayDebuggerCategoryReplicator:ClientDataPackPacket ``

функция Помощника для необязательной отправки DataPackPackets в виде функций RPC

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetClient.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Params `` | `` FGameplayDebuggerDataPackRPCParams `` | reference, const | — |

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:ClientDataPackPacket ``

## `` GameplayDebuggerCategoryReplicator:OnRep_ReplicatedData ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected.

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:OnRep_ReplicatedData ``

## `` GameplayDebuggerCategoryReplicator:ServerResetViewPoint ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:ServerResetViewPoint ``

## `` GameplayDebuggerCategoryReplicator:ServerSendCategoryInputEvent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CategoryId `` | `` int32 `` | — | — |
| `` HandlerId `` | `` int32 `` | — | — |

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:ServerSendCategoryInputEvent ``

## `` GameplayDebuggerCategoryReplicator:ServerSendCategoryNameInputEvent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CategoryName `` | `` FName `` | — | — |
| `` HandlerId `` | `` int32 `` | — | — |

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:ServerSendCategoryNameInputEvent ``

## `` GameplayDebuggerCategoryReplicator:ServerSendExtensionInputEvent ``

вспомогательная функция для репликации ввода для обработчиков расширений

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExtensionId `` | `` int32 `` | — | — |
| `` HandlerId `` | `` int32 `` | — | — |

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:ServerSendExtensionInputEvent ``

## `` GameplayDebuggerCategoryReplicator:ServerSetCategoryEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CategoryId `` | `` int32 `` | — | — |
| `` bEnable `` | `` bool `` | — | — |

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:ServerSetCategoryEnabled ``

## `` GameplayDebuggerCategoryReplicator:ServerSetCategoryNameEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CategoryName `` | `` FName `` | — | — |
| `` bEnable `` | `` bool `` | — | — |

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:ServerSetCategoryNameEnabled ``

## `` GameplayDebuggerCategoryReplicator:ServerSetDebugActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` bSelectInEditor `` | `` bool `` | — | — |

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:ServerSetDebugActor ``

## `` GameplayDebuggerCategoryReplicator:ServerSetEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnable `` | `` bool `` | — | — |

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:ServerSetEnabled ``

## `` GameplayDebuggerCategoryReplicator:ServerSetViewPoint ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, Protected, NetServer, HasDefaults, NetValidate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InViewLocation `` | `` FVector `` | reference, const | — |
| `` InViewDirection `` | `` FVector `` | reference, const | — |

`` /Script/GameplayDebugger.GameplayDebuggerCategoryReplicator:ServerSetViewPoint ``

