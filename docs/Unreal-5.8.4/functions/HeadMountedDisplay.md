# HeadMountedDisplay

[Все модули](README.md)

## `` HandKeypointConversion:Conv_HandKeypointToInt32 ``

Интерпретировать HandKeypoint как входные данные целочисленного типа, что полезно использовать для индексации в массивы данных ключевых точек рук.

Результат — `` int32 ``.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` input `` | `` EHandKeypoint `` | — | — |

`` /Script/HeadMountedDisplay.HandKeypointConversion:Conv_HandKeypointToInt32 ``

## `` MotionControllerComponent:GetAngularVelocity ``

Если система отслеживания движения предоставляет угловую скорость в данный момент времени, OutAngularVelocity будет означать эту скорость в град/с в пространстве мира Unreal, и функция будет возвращать значение true. При этом несложно повернуть контроллер больше чем на 0,5 или 1 оборот в секунду, однако некоторые математические операции (такие как преобразование в кватернион) теряют вращение за пределами 180 или 360 градусов.  В некоторых случаях это нормально, поскольку итоговое окончательное вращение будет таким же, но иногда это может привести к некорректным результатам.   Если угловая скорость будет недоступна, будет возвращено значение false.

Результат — `` bool ``.

Категория — Motion Controller Update.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutAngularVelocity `` | `` FRotator `` | out | — |

`` /Script/HeadMountedDisplay.MotionControllerComponent:GetAngularVelocity ``

## `` MotionControllerComponent:GetHandJointPosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — Motion Controller Update.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` jointIndex `` | `` int32 `` | — | — |
| `` bValueFound `` | `` bool `` | out | — |

`` /Script/HeadMountedDisplay.MotionControllerComponent:GetHandJointPosition ``

## `` MotionControllerComponent:GetLinearAcceleration ``

Если система отслеживания движения обеспечивает линейное ускорение в данный момент времени, вектор будет ускорением в см/(с^2) в пространстве мира Unreal, а функция будет возвращать значение true.  Если ускорение будет недоступно, возвращается false.

Результат — `` bool ``.

Категория — Motion Controller Update.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutLinearAcceleration `` | `` FVector `` | out | — |

`` /Script/HeadMountedDisplay.MotionControllerComponent:GetLinearAcceleration ``

## `` MotionControllerComponent:GetLinearVelocity ``

Если система отслеживания движения обеспечивает линейную скорость в данный момент времени, вектор будет скоростью в см/с в пространстве мира Unreal, а функция будет возвращать значение true.  Если скорость будет недоступна, возвращается false.

Результат — `` bool ``.

Категория — Motion Controller Update.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutLinearVelocity `` | `` FVector `` | out | — |

`` /Script/HeadMountedDisplay.MotionControllerComponent:GetLinearVelocity ``

## `` MotionControllerComponent:GetParameterValue ``

Возвращает значение пользовательского параметра, используемого в настоящее время контроллером движений (см. составляющая InUseMotionController). Действительно только для длительности OnMotionControllerUpdated

Результат — `` float ``.

Категория — Motion Controller Update.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` bValueFound `` | `` bool `` | out | — |

`` /Script/HeadMountedDisplay.MotionControllerComponent:GetParameterValue ``

## `` MotionControllerComponent:GetTrackingSource ``

В метаданных движка назначение этой функции не описано.

Результат — `` EControllerHand ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/HeadMountedDisplay.MotionControllerComponent:GetTrackingSource ``

## `` MotionControllerComponent:IsTracked ``

Определяет наличие у этого компонента корректного отслеживаемого устройства в этом кадре

Результат — `` bool ``.

Категория — MotionController.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/HeadMountedDisplay.MotionControllerComponent:IsTracked ``

## `` MotionControllerComponent:OnMotionControllerUpdated ``

Реализуемая функция Blueprint для реакции на обновлённые данные от контроллера движения (с тем, чтобы можно было использовать его пользовательские значения параметров)

Результат — `` void ``.

Категория — Motion Controller Update.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/HeadMountedDisplay.MotionControllerComponent:OnMotionControllerUpdated ``

## `` MotionControllerComponent:SetAssociatedPlayerIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewPlayer `` | `` int32 `` | const | — |

`` /Script/HeadMountedDisplay.MotionControllerComponent:SetAssociatedPlayerIndex ``

## `` MotionControllerComponent:SetTrackingMotionSource ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewSource `` | `` FName `` | const | — |

`` /Script/HeadMountedDisplay.MotionControllerComponent:SetTrackingMotionSource ``

## `` MotionControllerComponent:SetTrackingSource ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewSource `` | `` EControllerHand `` | const | — |

`` /Script/HeadMountedDisplay.MotionControllerComponent:SetTrackingSource ``

