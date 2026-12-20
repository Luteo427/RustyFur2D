# ChaosSolverEngine

[Все модули](README.md)

## `` ChaosSolverActor:SetAsCurrentWorldSolver ``

Делает это решение текущим решением мира. Динамически создаваемые объекты будут иметь состояние физики, созданное в этом решении.

Результат — `` void ``.

Категория — ChaosPhysics.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ChaosSolverEngine.ChaosSolverActor:SetAsCurrentWorldSolver ``

## `` ChaosSolverActor:SetSolverActive ``

Определяет способность вычислителя симулировать частицы, которыми он управляет

Результат — `` void ``.

Категория — ChaosPhysics.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bActive `` | `` bool `` | — | — |

`` /Script/ChaosSolverEngine.ChaosSolverActor:SetSolverActive ``

## `` ChaosSolverEngineBlueprintLibrary:ConvertPhysicsCollisionToHitResult ``

В метаданных движка назначение этой функции не описано.

Результат — `` FHitResult ``.

Категория — Chaos.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PhysicsCollision `` | `` FChaosPhysicsCollisionInfo `` | out, reference, const | — |

`` /Script/ChaosSolverEngine.ChaosSolverEngineBlueprintLibrary:ConvertPhysicsCollisionToHitResult ``

## `` OnChaosPhysicsCollision__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CollisionInfo `` | `` FChaosPhysicsCollisionInfo `` | out, reference, const | — |

`` /Script/ChaosSolverEngine.OnChaosPhysicsCollision__DelegateSignature ``

