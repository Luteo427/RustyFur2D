# CableComponent

[Все модули](README.md)

## `` CableComponent:GetAttachedActor ``

Получает актор, к которому прикреплён кабель *

Результат — `` AActor* ``.

Категория — Cable.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CableComponent.CableComponent:GetAttachedActor ``

## `` CableComponent:GetAttachedComponent ``

Получает определённый компонент USceneComponent, к которому прикреплён кабель *

Результат — `` USceneComponent* ``.

Категория — Cable.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CableComponent.CableComponent:GetAttachedComponent ``

## `` CableComponent:GetCableParticleLocations ``

Получить массив местонахождений частиц (в пространстве мира), формирующих кабельную симуляцию.

Результат — `` void ``.

Категория — Cable.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Locations `` | `` TArray<FVector> `` | out | — |

`` /Script/CableComponent.CableComponent:GetCableParticleLocations ``

## `` CableComponent:SetAttachEndTo ``

Прикрепляет конец кабеля к конкретному компоненту в пределах актора *

Результат — `` void ``.

Категория — Cable.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` ComponentProperty `` | `` FName `` | — | — |
| `` SocketName `` | `` FName `` | — | `` None `` |

`` /Script/CableComponent.CableComponent:SetAttachEndTo ``

## `` CableComponent:SetAttachEndToComponent ``

Прикрепляет конец кабеля к определённому компоненту *

Результат — `` void ``.

Категория — Cable.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` USceneComponent* `` | — | — |
| `` SocketName `` | `` FName `` | — | `` None `` |

`` /Script/CableComponent.CableComponent:SetAttachEndToComponent ``

