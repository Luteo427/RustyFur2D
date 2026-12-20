# AnimGraph

[Все модули](README.md)

## `` AnimGraphNodeCustomizationInterface:GetTitleColor ``

Получить настраиваемый цвет для этого узла

Результат — `` FLinearColor ``.

Категория — Customization.

Флаги — Native, Event, Public, HasDefaults, BlueprintEvent, Const.

`` /Script/AnimGraph.AnimGraphNodeCustomizationInterface:GetTitleColor ``

## `` AnimGraphNode_PoseDriver:CopyTargetsFromPoseAsset ``

Утилита для замены текущего контента PoseTargets информацией из приписанного PoseAsset

Результат — `` void ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:CopyTargetsFromPoseAsset ``

## `` AnimGraphNode_PoseDriver:GetDrivingBoneNames ``

Возвращает драйверу позы управляемые им кости по имени

Результат — `` void ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneNames `` | `` TArray<FName> `` | out | — |

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:GetDrivingBoneNames ``

## `` AnimGraphNode_PoseDriver:GetPoseDriverOutput ``

В метаданных движка назначение этой функции не описано.

Результат — `` EPoseDriverOutput ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:GetPoseDriverOutput ``

## `` AnimGraphNode_PoseDriver:GetPoseDriverSource ``

В метаданных движка назначение этой функции не описано.

Результат — `` EPoseDriverSource ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:GetPoseDriverSource ``

## `` AnimGraphNode_PoseDriver:GetRBFParameters ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRBFParams ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:GetRBFParameters ``

## `` AnimGraphNode_PoseDriver:GetSourceBoneNames ``

Возвращает драйверу позы его исходные кости по имени

Результат — `` void ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneNames `` | `` TArray<FName> `` | out | — |

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:GetSourceBoneNames ``

## `` AnimGraphNode_PoseDriver:SetDrivingBones ``

Установить драйверу позы управляемые им кости по имени

Результат — `` void ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:SetDrivingBones ``

## `` AnimGraphNode_PoseDriver:SetPoseDriverOutput ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DriverOutput `` | `` EPoseDriverOutput `` | — | — |

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:SetPoseDriverOutput ``

## `` AnimGraphNode_PoseDriver:SetPoseDriverSource ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DriverSource `` | `` EPoseDriverSource `` | — | — |

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:SetPoseDriverSource ``

## `` AnimGraphNode_PoseDriver:SetRBFParameters ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Parameters `` | `` FRBFParams `` | — | — |

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:SetRBFParameters ``

## `` AnimGraphNode_PoseDriver:SetSourceBones ``

Устанавливает драйверу позы его исходные кости по имени

Результат — `` void ``.

Категория — PoseDriver.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/AnimGraph.AnimGraphNode_PoseDriver:SetSourceBones ``

## `` AnimationGraph:GetGraphNodesOfClass ``

Возвращает узлы, содержащиеся в графе указанного (или дочернего) класса

Результат — `` void ``.

Категория — AnimationGraph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeClass `` | `` TSubclassOf<UAnimGraphNode_Base> `` | — | — |
| `` GraphNodes `` | `` TArray<UAnimGraphNode_Base*> `` | out | — |
| `` bIncludeChildClasses `` | `` bool `` | — | `` true `` |

`` /Script/AnimGraph.AnimationGraph:GetGraphNodesOfClass ``

