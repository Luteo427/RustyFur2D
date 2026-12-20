# ChaosCloth

[Все модули](README.md)

## `` ChaosClothingInteractor:ResetAndTeleport ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bReset `` | `` bool `` | — | `` false `` |
| `` bTeleport `` | `` bool `` | — | `` false `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:ResetAndTeleport ``

## `` ChaosClothingInteractor:SetAerodynamics ``

Не поддерживается. Эта функция не может задавать разные высокие и низкие значения для карт веса \'Сопротивление и подъём\'. Взамен используйте SetWind.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DragCoefficient `` | `` float `` | — | `` 0.070000 `` |
| `` LiftCoefficient `` | `` float `` | — | `` 0.035000 `` |
| `` WindVelocity `` | `` FVector `` | — | `` 0.000000,0.000000,0.000000 `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetAerodynamics ``

## `` ChaosClothingInteractor:SetAnimDrive ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimDriveStiffness `` | `` FVector2D `` | — | `` (X=0.000,Y=1.000) `` |
| `` AnimDriveDamping `` | `` FVector2D `` | — | `` (X=0.000,Y=1.000) `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetAnimDrive ``

## `` ChaosClothingInteractor:SetAnimDriveLinear ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimDriveStiffness `` | `` float `` | — | `` 0.000000 `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetAnimDriveLinear ``

## `` ChaosClothingInteractor:SetBackstop ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | — | `` true `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetBackstop ``

## `` ChaosClothingInteractor:SetCollision ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CollisionThickness `` | `` float `` | — | `` 1.000000 `` |
| `` FrictionCoefficient `` | `` float `` | — | `` 0.800000 `` |
| `` bUseCCD `` | `` bool `` | — | `` false `` |
| `` SelfCollisionThickness `` | `` float `` | — | `` 2.000000 `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetCollision ``

## `` ChaosClothingInteractor:SetDamping ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DampingCoefficient `` | `` float `` | — | `` 0.010000 `` |
| `` LocalDampingCoefficient `` | `` float `` | — | `` 0.000000 `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetDamping ``

## `` ChaosClothingInteractor:SetGravity ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GravityScale `` | `` float `` | — | `` 1.000000 `` |
| `` bIsGravityOverridden `` | `` bool `` | — | `` false `` |
| `` GravityOverride `` | `` FVector `` | — | `` 0.000000,0.000000,-981.000000 `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetGravity ``

## `` ChaosClothingInteractor:SetLongRangeAttachment ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TetherStiffness `` | `` FVector2D `` | — | `` (X=1.000,Y=1.000) `` |
| `` TetherScale `` | `` FVector2D `` | — | `` (X=1.000,Y=1.000) `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetLongRangeAttachment ``

## `` ChaosClothingInteractor:SetLongRangeAttachmentLinear ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TetherStiffness `` | `` float `` | — | `` 1.000000 `` |
| `` TetherScale `` | `` float `` | — | `` 1.000000 `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetLongRangeAttachmentLinear ``

## `` ChaosClothingInteractor:SetMaterial ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeStiffness `` | `` FVector2D `` | — | `` (X=1.000,Y=1.000) `` |
| `` BendingStiffness `` | `` FVector2D `` | — | `` (X=1.000,Y=1.000) `` |
| `` AreaStiffness `` | `` FVector2D `` | — | `` (X=1.000,Y=1.000) `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetMaterial ``

## `` ChaosClothingInteractor:SetMaterialBuckling ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BucklingRatio `` | `` FVector2D `` | — | `` (X=0.000,Y=0.000) `` |
| `` BucklingStiffness `` | `` FVector2D `` | — | `` (X=1.000,Y=1.000) `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetMaterialBuckling ``

## `` ChaosClothingInteractor:SetMaterialLinear ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeStiffness `` | `` float `` | — | `` 1.000000 `` |
| `` BendingStiffness `` | `` float `` | — | `` 1.000000 `` |
| `` AreaStiffness `` | `` float `` | — | `` 1.000000 `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetMaterialLinear ``

## `` ChaosClothingInteractor:SetPressure ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pressure `` | `` FVector2D `` | — | `` (X=0.000,Y=1.000) `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetPressure ``

## `` ChaosClothingInteractor:SetVelocityClamps ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnableLinearVelocityClamping `` | `` bool `` | — | `` false `` |
| `` MaxLinearVelocity `` | `` FVector `` | — | `` 1000.000000,1000.000000,1000.000000 `` |
| `` bEnableLinearAccelerationClamping `` | `` bool `` | — | `` false `` |
| `` MaxLinearAcceleration `` | `` FVector `` | — | `` 60000.000000,60000.000000,60000.000000 `` |
| `` bEnableAngularVelocityClamping `` | `` bool `` | — | `` false `` |
| `` MaxAngularVelocity `` | `` float `` | — | `` 200.000000 `` |
| `` bEnableAngularAccelerationClamping `` | `` bool `` | — | `` false `` |
| `` MaxAngularAcceleration `` | `` float `` | — | `` 12000.000000 `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetVelocityClamps ``

## `` ChaosClothingInteractor:SetVelocityScale ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LinearVelocityScale `` | `` FVector `` | — | `` 0.750000,0.750000,0.750000 `` |
| `` AngularVelocityScale `` | `` float `` | — | `` 0.750000 `` |
| `` FictitiousAngularScale `` | `` float `` | — | `` 1.000000 `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetVelocityScale ``

## `` ChaosClothingInteractor:SetWind ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ClothingSimulation.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Drag `` | `` FVector2D `` | — | `` (X=0.070,Y=0.500) `` |
| `` Lift `` | `` FVector2D `` | — | `` (X=0.070,Y=0.500) `` |
| `` AirDensity `` | `` float `` | — | `` 0.000001 `` |
| `` WindVelocity `` | `` FVector `` | — | `` 0.000000,0.000000,0.000000 `` |
| `` OuterDrag `` | `` FVector2D `` | — | `` (X=0.070,Y=0.500) `` |
| `` OuterLift `` | `` FVector2D `` | — | `` (X=0.070,Y=0.500) `` |

`` /Script/ChaosCloth.ChaosClothingInteractor:SetWind ``

