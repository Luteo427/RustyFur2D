# Buoyancy

[Все модули](README.md)

## `` BuoyancyEventInterface:OnSurfaceTouchBegin ``

Вызывается, если часть погружённого симулированного актора первой соприкасается с
поверхностью воды. Это может быть реализовано для отдельных
частей одного сложного тела.

Результат — `` void ``.

Категория — WaterBody.

Флаги — RequiredAPI, Event, Public, HasOutParms, HasDefaults, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WaterBodyActor `` | `` AWaterBody* `` | — | — |
| `` WaterComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` SubmergedComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` SubmergedVolume `` | `` float `` | — | — |
| `` SubmergedCenterOfMass `` | `` FVector `` | out, reference, const | — |
| `` SubmergedVelocity `` | `` FVector `` | out, reference, const | — |

`` /Script/Buoyancy.BuoyancyEventInterface:OnSurfaceTouchBegin ``

## `` BuoyancyEventInterface:OnSurfaceTouchEnd ``

Вызывается, если погружённое тело теряет контакт с поверхностью воды. Это
может быть связано с полным погружением или полным выходом из воды.

Результат — `` void ``.

Категория — WaterBody.

Флаги — RequiredAPI, Event, Public, HasOutParms, HasDefaults, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WaterBodyActor `` | `` AWaterBody* `` | — | — |
| `` WaterComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` SubmergedComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` SubmergedVolume `` | `` float `` | — | — |
| `` SubmergedCenterOfMass `` | `` FVector `` | out, reference, const | — |
| `` SubmergedVelocity `` | `` FVector `` | out, reference, const | — |

`` /Script/Buoyancy.BuoyancyEventInterface:OnSurfaceTouchEnd ``

## `` BuoyancyEventInterface:OnSurfaceTouching ``

Обычно вызывается, если объекты поддерживают контакт с поверхностью воды.
Может вызываться несколько раз для различных частей объекта.

Результат — `` void ``.

Категория — WaterBody.

Флаги — RequiredAPI, Event, Public, HasOutParms, HasDefaults, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WaterBodyActor `` | `` AWaterBody* `` | — | — |
| `` WaterComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` SubmergedComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` SubmergedVolume `` | `` float `` | — | — |
| `` SubmergedCenterOfMass `` | `` FVector `` | out, reference, const | — |
| `` SubmergedVelocity `` | `` FVector `` | out, reference, const | — |

`` /Script/Buoyancy.BuoyancyEventInterface:OnSurfaceTouching ``

## `` BuoyancySubsystem:IsEnabled ``

Вернуть true, если подсистема включена и выполняется

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, Const.

`` /Script/Buoyancy.BuoyancySubsystem:IsEnabled ``

