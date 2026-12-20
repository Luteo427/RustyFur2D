# CompositeCore

[Все модули](README.md)

## `` CompositeCoreSubsystem:RegisterPrimitive ``

Зарегистрировать одиночный примитив для комбинированной графики.

Результат — `` void ``.

Категория — Composite Core.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPrimitiveComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` HoldoutManagement `` | `` ECompositeCoreHoldoutManagement `` | — | `` Automatic `` |

`` /Script/CompositeCore.CompositeCoreSubsystem:RegisterPrimitive ``

## `` CompositeCoreSubsystem:UnregisterPrimitive ``

Отменить регистрацию одиночного примитива для комбинированной графики.

Результат — `` void ``.

Категория — Composite Core.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPrimitiveComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` HoldoutManagement `` | `` ECompositeCoreHoldoutManagement `` | — | `` Automatic `` |

`` /Script/CompositeCore.CompositeCoreSubsystem:UnregisterPrimitive ``

## `` HoldoutCompositeComponent:IsEnabled ``

Получить состояние включения компонента.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CompositeCore.HoldoutCompositeComponent:IsEnabled ``

## `` HoldoutCompositeComponent:SetEnabled ``

Задать состояние включения компонента.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInEnabled `` | `` bool `` | — | — |

`` /Script/CompositeCore.HoldoutCompositeComponent:SetEnabled ``

