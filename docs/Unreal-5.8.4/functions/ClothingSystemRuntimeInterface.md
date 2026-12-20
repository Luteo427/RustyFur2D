# ClothingSystemRuntimeInterface

[Все модули](README.md)

## `` ClothingSimulationInteractor:ClothConfigUpdated ``

Вызывается для обновления конфигурации ткани без перезапуска симуляции.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Native, Public, BlueprintCallable.

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:ClothConfigUpdated ``

## `` ClothingSimulationInteractor:DisableGravityOverride ``

Отключить любое установленное переопределение гравитации.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Native, Public, BlueprintCallable.

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:DisableGravityOverride ``

## `` ClothingSimulationInteractor:EnableGravityOverride ``

Задать новое переопределение гравитации и включить его.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVector `` | `` FVector `` | out, reference, const | — |

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:EnableGravityOverride ``

## `` ClothingSimulationInteractor:GetClothingInteractor ``

Вернуть метод взаимодействия с одеждой для этой симуляции.

Результат — `` UClothingInteractor* ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ClothingAssetName `` | `` FName `` | const | — |

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:GetClothingInteractor ``

## `` ClothingSimulationInteractor:GetNumCloths ``

Вернуть количество симулированных тканей.

Результат — `` int32 ``.

Категория — ClothingSimulation.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:GetNumCloths ``

## `` ClothingSimulationInteractor:GetNumDynamicParticles ``

Вернуть количество динамических (симулированных) частиц.

Результат — `` int32 ``.

Категория — ClothingSimulation.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:GetNumDynamicParticles ``

## `` ClothingSimulationInteractor:GetNumIterations ``

Возвращает количество итераций вычислителя.
Это число может отличаться от заданного, если симуляция ещё не обновлена.

Результат — `` int32 ``.

Категория — ClothingSimulation.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:GetNumIterations ``

## `` ClothingSimulationInteractor:GetNumKinematicParticles ``

Возвращает количество кинематических (анимированных) частиц.

Результат — `` int32 ``.

Категория — ClothingSimulation.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:GetNumKinematicParticles ``

## `` ClothingSimulationInteractor:GetNumSubsteps ``

Возвращает количество подразделений вычислителя./
Это число может отличаться от заданного, если симуляция ещё не обновлена.

Результат — `` int32 ``.

Категория — ClothingSimulation.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:GetNumSubsteps ``

## `` ClothingSimulationInteractor:GetSimulationTime ``

Возвращает текущее среднее время симуляции в мс.

Результат — `` float ``.

Категория — ClothingSimulation.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:GetSimulationTime ``

## `` ClothingSimulationInteractor:PhysicsAssetUpdated ``

Вызывается для обновления конфигурации столкновения без перезапуска симуляции.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Native, Public, BlueprintCallable.

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:PhysicsAssetUpdated ``

## `` ClothingSimulationInteractor:SetAnimDriveSpringStiffness ``

Задаёт жёсткость эластичного элемента для привода анимации.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStiffness `` | `` float `` | — | — |

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:SetAnimDriveSpringStiffness ``

## `` ClothingSimulationInteractor:SetMaxNumIterations ``

Задаёт максимальное количество итераций вычислителя.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaxNumIterations `` | `` int32 `` | — | `` 10 `` |

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:SetMaxNumIterations ``

## `` ClothingSimulationInteractor:SetNumIterations ``

Задаёт максимальное количество итераций вычислителя.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumIterations `` | `` int32 `` | — | `` 1 `` |

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:SetNumIterations ``

## `` ClothingSimulationInteractor:SetNumSubsteps ``

Задаёт количество подпунктов или подразделений.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumSubsteps `` | `` int32 `` | — | `` 1 `` |

`` /Script/ClothingSystemRuntimeInterface.ClothingSimulationInteractor:SetNumSubsteps ``

