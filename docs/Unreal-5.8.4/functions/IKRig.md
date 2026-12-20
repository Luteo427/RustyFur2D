# IKRig

[Все модули](README.md)

## `` IKGoalCreatorInterface:AddIKGoals ``

Добавьте свои цели на карту OutGoals (но не удалите при этом существующие цели!)

Результат — `` void ``.

Категория — IKRigGoals.

Флаги — Native, Event, Public, HasOutParms, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutGoals `` | `` TMap<FName,FIKRigGoal> `` | out | — |

`` /Script/IKRig.IKGoalCreatorInterface:AddIKGoals ``

## `` IKRetargetAdditivePoseController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetPoseOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetAdditivePoseOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetAdditivePoseController:GetSettings ``

## `` IKRetargetAdditivePoseController:SetSettings ``

Задаёт настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetPoseOpSettings, содержащая все настройки, применяемые к этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetAdditivePoseOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetAdditivePoseController:SetSettings ``

## `` IKRetargetAlignPoleVectorController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetAlignPoleVectorOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetAlignPoleVectorOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetAlignPoleVectorController:GetSettings ``

## `` IKRetargetAlignPoleVectorController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetAlignPoleVectorOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetAlignPoleVectorOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetAlignPoleVectorController:SetSettings ``

## `` IKRetargetBlendToSourceController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKBlendToSourceChainSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetBlendToSourceOpSettings ``.

Категория — Settings.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetBlendToSourceController:GetSettings ``

## `` IKRetargetBlendToSourceController:SetSettings ``

Задаёт настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKBlendToSourceChainSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetBlendToSourceOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetBlendToSourceController:SetSettings ``

## `` IKRetargetCopyBasePoseController:AddBoneToExclude ``

Добавить кость в массив "BonesToExclude"

Результат — `` void ``.

Категория — ExcludedBones.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargetCopyBasePoseController:AddBoneToExclude ``

## `` IKRetargetCopyBasePoseController:GetBonesToExclude ``

Получить массив всех исключённых костей.

Результат — `` TArray<FName> ``.

Категория — ExcludedBones.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRig.IKRetargetCopyBasePoseController:GetBonesToExclude ``

## `` IKRetargetCopyBasePoseController:GetCopyFromStart ``

Получить название кости, которая будет использоваться в качестве "Копировать с начала" в операции

Результат — `` FName ``.

Категория — CopyFromStart.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRig.IKRetargetCopyBasePoseController:GetCopyFromStart ``

## `` IKRetargetCopyBasePoseController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetCopyBasePoseOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetCopyBasePoseOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetCopyBasePoseController:GetSettings ``

## `` IKRetargetCopyBasePoseController:ResetBonesToExclude ``

Сбросить массив исключаемых костей

Результат — `` void ``.

Категория — ExcludedBones.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/IKRig.IKRetargetCopyBasePoseController:ResetBonesToExclude ``

## `` IKRetargetCopyBasePoseController:SetCopyFromStart ``

Задать название кости, которая будет использоваться в качестве "Копировать с начала" в операции

Результат — `` void ``.

Категория — CopyFromStart.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargetCopyBasePoseController:SetCopyFromStart ``

## `` IKRetargetCopyBasePoseController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetCopyBasePoseOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetCopyBasePoseOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetCopyBasePoseController:SetSettings ``

## `` IKRetargetCurveRemapController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetCurveRemapOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetCurveRemapOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetCurveRemapController:GetSettings ``

## `` IKRetargetCurveRemapController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetCurveRemapOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetCurveRemapOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetCurveRemapController:SetSettings ``

## `` IKRetargetFKChainsController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetFKChainsOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetFKChainsOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetFKChainsController:GetSettings ``

## `` IKRetargetFKChainsController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetFKChainsOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetFKChainsOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetFKChainsController:SetSettings ``

## `` IKRetargetFilterBoneController:AddBoneToFilter ``

Добавить целевую кость к фильтру.

Результат — `` void ``.

Категория — BonePairs.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTargetBone `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargetFilterBoneController:AddBoneToFilter ``

## `` IKRetargetFilterBoneController:ClearBonesToFilter ``

Очистить все кости

Результат — `` void ``.

Категория — BonePairs.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetFilterBoneController:ClearBonesToFilter ``

## `` IKRetargetFilterBoneController:GetAllBonesToFilter ``

Получить все кости, сохранённые в операции.
@return Массив названий целевой кости

Результат — `` TArray<FName> ``.

Категория — BonePairs.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetFilterBoneController:GetAllBonesToFilter ``

## `` IKRetargetFilterBoneController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetPinBoneOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetFilterBoneOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetFilterBoneController:GetSettings ``

## `` IKRetargetFilterBoneController:SetSettings ``

Задать настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetPinBoneOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetFilterBoneOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetFilterBoneController:SetSettings ``

## `` IKRetargetFloorConstraintController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetFloorConstraintOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetFloorConstraintOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetFloorConstraintController:GetSettings ``

## `` IKRetargetFloorConstraintController:SetSettings ``

Задаёт настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetFloorConstraintOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetFloorConstraintOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetFloorConstraintController:SetSettings ``

## `` IKRetargetIKChainsController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetIKChainsOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetIKChainsOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetIKChainsController:GetSettings ``

## `` IKRetargetIKChainsController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetIKChainsOpSettings, содержащая все настройки для этой операции.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetIKChainsOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetIKChainsController:SetSettings ``

## `` IKRetargetOffsetGoalsController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetOffsetGoalsOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetOffsetGoalsOpSettings ``.

Категория — Settings.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetOffsetGoalsController:GetSettings ``

## `` IKRetargetOffsetGoalsController:SetSettings ``

Задаёт настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetOffsetGoalsOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetOffsetGoalsOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetOffsetGoalsController:SetSettings ``

## `` IKRetargetPelvisMotionController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetPelvisMotionOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetPelvisMotionOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetPelvisMotionController:GetSettings ``

## `` IKRetargetPelvisMotionController:GetSourcePelvisBone ``

Получить кость таза для источника.
@return название кости таза в исходном скелете.

Результат — `` FName ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetPelvisMotionController:GetSourcePelvisBone ``

## `` IKRetargetPelvisMotionController:GetTargetPelvisBone ``

Получить кость таза для цели.
@return название кости таза в целевом скелете.

Результат — `` FName ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetPelvisMotionController:GetTargetPelvisBone ``

## `` IKRetargetPelvisMotionController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetPelvisMotionOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetPelvisMotionOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetPelvisMotionController:SetSettings ``

## `` IKRetargetPelvisMotionController:SetSourcePelvisBone ``

Задать кость таза для источника.
@param InSourcePelvisBone Название кости таза в исходном скелете.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSourcePelvisBone `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargetPelvisMotionController:SetSourcePelvisBone ``

## `` IKRetargetPelvisMotionController:SetTargetPelvisBone ``

Задать кость таза для цели.
@param InTargetPelvisBone Название кости таза в целевом скелете.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTargetPelvisBone `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargetPelvisMotionController:SetTargetPelvisBone ``

## `` IKRetargetPinBoneController:ClearAllBonePairs ``

Очистить все пары костей

Результат — `` void ``.

Категория — BonePairs.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetPinBoneController:ClearAllBonePairs ``

## `` IKRetargetPinBoneController:GetAllBonePairs ``

Получить все пары костей, сохраняемых в данный момент в операции.
@return Карта с целевыми костями в качестве опорных кадров и исходными кадрами в качестве значений.

Результат — `` TMap<FName,FName> ``.

Категория — BonePairs.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetPinBoneController:GetAllBonePairs ``

## `` IKRetargetPinBoneController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetPinBoneOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetPinBoneOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetPinBoneController:GetSettings ``

## `` IKRetargetPinBoneController:SetBonePair ``

Добавить пару костей для копирования анимации между ними.
@param InBoneToCopyFrom — название кости, с которой копируется анимация
@param InBoneToCopyTo — название кости, на которую копируется анимация
ПРИМЕЧАНИЕ. Если целевая кость уже присутствует в операции, она обновляется с новой исходной костью, с которой выполняется копирование.

Результат — `` void ``.

Категория — BonePairs.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneToCopyFrom `` | `` FName `` | const | — |
| `` InBoneToCopyTo `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargetPinBoneController:SetBonePair ``

## `` IKRetargetPinBoneController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetPinBoneOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetPinBoneOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetPinBoneController:SetSettings ``

## `` IKRetargetPoseController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetPoseOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetPoseOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetPoseController:GetSettings ``

## `` IKRetargetPoseController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetPoseOpSettings, содержащая все настройки, применяемые к этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetPoseOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetPoseController:SetSettings ``

## `` IKRetargetRootMotionController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetRootMotionOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetRootMotionOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetRootMotionController:GetSettings ``

## `` IKRetargetRootMotionController:GetSourceRootBone ``

Получить корневую кость для источника.
@return название корневой кости в исходном скелете.

Результат — `` FName ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetRootMotionController:GetSourceRootBone ``

## `` IKRetargetRootMotionController:GetTargetPelvisBone ``

Получить кость таза для цели.
@return название кости таза в целевом скелете.

Результат — `` FName ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetRootMotionController:GetTargetPelvisBone ``

## `` IKRetargetRootMotionController:GetTargetRootBone ``

Получить корневую кость для цели.
@return название корневой кости в целевом скелете.

Результат — `` FName ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetRootMotionController:GetTargetRootBone ``

## `` IKRetargetRootMotionController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetRootMotionOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetRootMotionOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetRootMotionController:SetSettings ``

## `` IKRetargetRootMotionController:SetSourceRootBone ``

Задать корневую кость для источника.
@param InSourceRootBone Название корневой кости в исходном скелете.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSourceRootBone `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargetRootMotionController:SetSourceRootBone ``

## `` IKRetargetRootMotionController:SetTargetPelvisBone ``

Задать кость таза для цели.
@param InTargetPelvisBone Название кости таза в целевом скелете.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTargetPelvisBone `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargetRootMotionController:SetTargetPelvisBone ``

## `` IKRetargetRootMotionController:SetTargetRootBone ``

Задать корневую кость для цели.
@param InTargetRootBone Название корневой кости в целевом скелете.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTargetRootBone `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargetRootMotionController:SetTargetRootBone ``

## `` IKRetargetRunIKRigController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetRunIKRigOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetRunIKRigOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetRunIKRigController:GetSettings ``

## `` IKRetargetRunIKRigController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetRunIKRigOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetRunIKRigOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetRunIKRigController:SetSettings ``

## `` IKRetargetScaleGoalsController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetScaleGoalsOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetScaleGoalsOpSettings ``.

Категория — Settings.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetScaleGoalsController:GetSettings ``

## `` IKRetargetScaleGoalsController:SetSettings ``

Задаёт настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetScaleGoalsOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetScaleGoalsOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetScaleGoalsController:SetSettings ``

## `` IKRetargetScaleSourceController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetScaleSourceOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetScaleSourceOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetScaleSourceController:GetSettings ``

## `` IKRetargetScaleSourceController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetScaleSourceOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetScaleSourceOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetScaleSourceController:SetSettings ``

## `` IKRetargetSpeedPlantingController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetSpeedPlantingOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetSpeedPlantingOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetSpeedPlantingController:GetSettings ``

## `` IKRetargetSpeedPlantingController:SetSettings ``

Установить настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetSpeedPlantingOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetSpeedPlantingOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetSpeedPlantingController:SetSettings ``

## `` IKRetargetStretchChainController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetStretchChainOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetStretchChainOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetStretchChainController:GetSettings ``

## `` IKRetargetStretchChainController:SetSettings ``

Задаёт настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetStretchChainOpSettings, содержащая все настройки, применяемые к этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetStretchChainOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetStretchChainController:SetSettings ``

## `` IKRetargetStrideWarpingController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetStrideWarpingOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetStrideWarpingOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetStrideWarpingController:GetSettings ``

## `` IKRetargetStrideWarpingController:SetSettings ``

Установить настройки вычислителя. Ввод — пользовательский тип структуры для этого вычислителя.
@param InSettings Структура FIKRetargetStrideWarpingOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetStrideWarpingOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetStrideWarpingController:SetSettings ``

## `` IKRetargetWeaponGoalsOpController:GetSettings ``

Получить текущие настройки операции в виде структуры.
@return Структура FIKRetargetWeaponGoalsOpSettings с текущими настройками, используемыми операцией.

Результат — `` FIKRetargetWeaponGoalsOpSettings ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRetargetWeaponGoalsOpController:GetSettings ``

## `` IKRetargetWeaponGoalsOpController:SetSettings ``

Задаёт настройки операции. Ввод является пользовательским типом структуры данной операции.
@param InSettings Структура FIKRetargetWeaponGoalsOpSettings, содержащая все настройки для этой операции

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRetargetWeaponGoalsOpSettings `` | — | — |

`` /Script/IKRig.IKRetargetWeaponGoalsOpController:SetSettings ``

## `` IKRetargeter:GetChainSettingsFromRetargetAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTargetChainSettings ``.

Категория — RetargetAsset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetAsset `` | `` UIKRetargeter* `` | const | — |
| `` TargetChainName `` | `` FName `` | const | — |
| `` OptionalProfileName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargeter:GetChainSettingsFromRetargetAsset ``

## `` IKRetargeter:GetChainSettingsFromRetargetProfile ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTargetChainSettings ``.

Категория — RetargetProfile.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetProfile `` | `` FRetargetProfile `` | out, reference | — |
| `` TargetChainName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargeter:GetChainSettingsFromRetargetProfile ``

## `` IKRetargeter:GetChainUsingGoalFromRetargetAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTargetChainSettings ``.

Категория — RetargetAsset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetAsset `` | `` UIKRetargeter* `` | const | — |
| `` IKGoalName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargeter:GetChainUsingGoalFromRetargetAsset ``

## `` IKRetargeter:GetGlobalSettingsFromRetargetAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RetargetAsset.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetAsset `` | `` UIKRetargeter* `` | const | — |
| `` OptionalProfileName `` | `` FName `` | const | — |
| `` OutSettings `` | `` FRetargetGlobalSettings `` | out | — |

`` /Script/IKRig.IKRetargeter:GetGlobalSettingsFromRetargetAsset ``

## `` IKRetargeter:GetGlobalSettingsFromRetargetProfile ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRetargetGlobalSettings ``.

Категория — RetargetProfile.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetProfile `` | `` FRetargetProfile `` | out, reference | — |

`` /Script/IKRig.IKRetargeter:GetGlobalSettingsFromRetargetProfile ``

## `` IKRetargeter:GetRootSettingsFromRetargetAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RetargetAsset.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetAsset `` | `` UIKRetargeter* `` | const | — |
| `` OptionalProfileName `` | `` FName `` | const | — |
| `` OutSettings `` | `` FTargetRootSettings `` | out | — |

`` /Script/IKRig.IKRetargeter:GetRootSettingsFromRetargetAsset ``

## `` IKRetargeter:GetRootSettingsFromRetargetProfile ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTargetRootSettings ``.

Категория — RetargetProfile.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetProfile `` | `` FRetargetProfile `` | out, reference | — |

`` /Script/IKRig.IKRetargeter:GetRootSettingsFromRetargetProfile ``

## `` IKRetargeter:HasSourceIKRig ``

Возвращает значение true, если исходный ИК каркаса назначен

Результат — `` bool ``.

Категория — RetargetProfile.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRig.IKRetargeter:HasSourceIKRig ``

## `` IKRetargeter:HasTargetIKRig ``

Возвращает значение true, если целевой ИК каркаса назначен

Результат — `` bool ``.

Категория — RetargetProfile.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRig.IKRetargeter:HasTargetIKRig ``

## `` IKRetargeter:SetChainFKSettingsInRetargetProfile ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RetargetProfile.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetProfile `` | `` FRetargetProfile `` | out, reference | — |
| `` FKSettings `` | `` FTargetChainFKSettings `` | out, reference, const | — |
| `` TargetChainName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargeter:SetChainFKSettingsInRetargetProfile ``

## `` IKRetargeter:SetChainIKSettingsInRetargetProfile ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RetargetProfile.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetProfile `` | `` FRetargetProfile `` | out, reference | — |
| `` IKSettings `` | `` FTargetChainIKSettings `` | out, reference, const | — |
| `` TargetChainName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargeter:SetChainIKSettingsInRetargetProfile ``

## `` IKRetargeter:SetChainSettingsInRetargetProfile ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RetargetProfile.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetProfile `` | `` FRetargetProfile `` | out, reference | — |
| `` ChainSettings `` | `` FTargetChainSettings `` | out, reference, const | — |
| `` TargetChainName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargeter:SetChainSettingsInRetargetProfile ``

## `` IKRetargeter:SetChainSpeedPlantSettingsInRetargetProfile ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RetargetProfile.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetProfile `` | `` FRetargetProfile `` | out, reference | — |
| `` SpeedPlantSettings `` | `` FTargetChainSpeedPlantSettings `` | out, reference, const | — |
| `` TargetChainName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRetargeter:SetChainSpeedPlantSettingsInRetargetProfile ``

## `` IKRetargeter:SetGlobalSettingsInRetargetProfile ``

Установить глобальные настройки в профиле переноса (для bApplyChainSettings устанавливается true).

Результат — `` void ``.

Категория — RetargetProfile.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetProfile `` | `` FRetargetProfile `` | out, reference | — |
| `` GlobalSettings `` | `` FRetargetGlobalSettings `` | out, reference, const | — |

`` /Script/IKRig.IKRetargeter:SetGlobalSettingsInRetargetProfile ``

## `` IKRetargeter:SetRootSettingsInRetargetProfile ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RetargetProfile.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RetargetProfile `` | `` FRetargetProfile `` | out, reference | — |
| `` RootSettings `` | `` FTargetRootSettings `` | out, reference, const | — |

`` /Script/IKRig.IKRetargeter:SetRootSettingsInRetargetProfile ``

## `` IKRigBodyMoverController:GetGoalSettings ``

Получить настройки указанной цели.
@param InGoalName название цели, для которой нужно получить настройки
@return возвращает структуру FIKRigBodyMoverGoalSettings (будет пустой, если указанная цель не принадлежит этому вычислителю)

Результат — `` FIKRigBodyMoverGoalSettings ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGoalName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRigBodyMoverController:GetGoalSettings ``

## `` IKRigBodyMoverController:GetSolverSettings ``

Получить текущие настройки вычислителя в виде структуры.
@return Структура FIKRigBodyMoverSettings с текущими настройками, используемыми вычислителем.

Результат — `` FIKRigBodyMoverSettings ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRigBodyMoverController:GetSolverSettings ``

## `` IKRigBodyMoverController:SetGoalSettings ``

Задать настройки указанной цели.
@param InGoalName: название цели, для которой задаются настройки.
@param InSettings: пользовательский тип структуры, содержащий все настройки цели

Результат — `` void ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGoalName `` | `` FName `` | const | — |
| `` InSettings `` | `` FIKRigBodyMoverGoalSettings `` | — | — |

`` /Script/IKRig.IKRigBodyMoverController:SetGoalSettings ``

## `` IKRigBodyMoverController:SetSolverSettings ``

Установить настройки вычислителя. Ввод — пользовательский тип структуры для этого вычислителя.
@param InSettings Структура FIKRigBodyMoverSettings, содержащая все настройки для этого вычислителя

Результат — `` void ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRigBodyMoverSettings `` | — | — |

`` /Script/IKRig.IKRigBodyMoverController:SetSolverSettings ``

## `` IKRigComponent:ClearAllGoals ``

Удалить все цели, хранящиеся в этом компоненте.

Результат — `` void ``.

Категория — IKRigGoals.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRigComponent:ClearAllGoals ``

## `` IKRigComponent:SetIKRigGoal ``

Применить IKRigGoal и сохранить в этой оснастке. Целевое преобразование, предполагаемое в пространстве компонентов скелетной сетки.

Результат — `` void ``.

Категория — IKRigGoals.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Goal `` | `` FIKRigGoal `` | out, reference, const | — |

`` /Script/IKRig.IKRigComponent:SetIKRigGoal ``

## `` IKRigComponent:SetIKRigGoalPositionAndRotation ``

Задать положение и вращение цели в скелетной анимации с ИК (предположительно в пространстве компонентов скелетной сетки) с отдельными значениями альфа.

Результат — `` void ``.

Категория — IKRigGoals.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |
| `` Position `` | `` FVector `` | const | — |
| `` Rotation `` | `` FQuat `` | const | — |
| `` PositionAlpha `` | `` float `` | const | — |
| `` RotationAlpha `` | `` float `` | const | — |

`` /Script/IKRig.IKRigComponent:SetIKRigGoalPositionAndRotation ``

## `` IKRigComponent:SetIKRigGoalTransform ``

Задать преобразование цели в скелетной анимации с ИК (предположительно в пространстве компонентов скелетной сетки) с отдельными значениями альфа.

Результат — `` void ``.

Категория — IKRigGoals.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |
| `` Transform `` | `` FTransform `` | const | — |
| `` PositionAlpha `` | `` float `` | const | — |
| `` RotationAlpha `` | `` float `` | const | — |

`` /Script/IKRig.IKRigComponent:SetIKRigGoalTransform ``

## `` IKRigFBIKController:GetBoneSettings ``

Получить настройки по конкретной кости.
Обратите внимание: настройки кости появятся только после вызова AddBoneSettings() с помощью контроллера ИК каркаса.
@param InBoneName Название кости, для которой нужно получить настройки
@return Структура FIKRigFBIKBoneSettings со всеми настройками для указанной кости (или пустая, если настроек нет)

Результат — `` FIKRigFBIKBoneSettings ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRigFBIKController:GetBoneSettings ``

## `` IKRigFBIKController:GetGoalSettings ``

Получить настройки указанной цели.
@param InGoalName Название цели, для которой нужно получить настройки
@return Возвращает структуру FIKRigFBIKGoalSettings (будет пустой, если указанная цель не принадлежит этому вычислителю)

Результат — `` FIKRigFBIKGoalSettings ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGoalName `` | `` FName `` | const | — |

`` /Script/IKRig.IKRigFBIKController:GetGoalSettings ``

## `` IKRigFBIKController:GetSolverSettings ``

Получить текущие настройки вычислителя в виде структуры.
@return Структура FIKRigFBIKSettings с текущими настройками, используемыми вычислителем.

Результат — `` FIKRigFBIKSettings ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRigFBIKController:GetSolverSettings ``

## `` IKRigFBIKController:SetBoneSettings ``

Применить настройки к указанной кости
@param InBoneName Название кости, к которой применяются настройки
@param InSettings Структура FIKRigFBIKBoneSettings, содержащая настройки

Результат — `` void ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |
| `` InSettings `` | `` FIKRigFBIKBoneSettings `` | — | — |

`` /Script/IKRig.IKRigFBIKController:SetBoneSettings ``

## `` IKRigFBIKController:SetGoalSettings ``

Задать настройки указанной цели.
@param InGoalName: название цели, для которой задаются настройки.
@param InSettings: пользовательский тип структуры, содержащий все настройки FBIK

Результат — `` void ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGoalName `` | `` FName `` | const | — |
| `` InSettings `` | `` FIKRigFBIKGoalSettings `` | — | — |

`` /Script/IKRig.IKRigFBIKController:SetGoalSettings ``

## `` IKRigFBIKController:SetSolverSettings ``

Установить настройки вычислителя. Ввод — пользовательский тип структуры для этого вычислителя.
@param InSettings Структура FIKRigFBIKSettings, содержащая все настройки для этого вычислителя

Результат — `` void ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRigFBIKSettings `` | — | — |

`` /Script/IKRig.IKRigFBIKController:SetSolverSettings ``

## `` IKRigFBIKSolver:GetBoneSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UIKRig_FBIKBoneSettings*> ``.

Флаги — Final, Native, Public.

`` /Script/IKRig.IKRigFBIKSolver:GetBoneSettings ``

## `` IKRigFBIKSolver:GetEffectors ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UIKRig_FBIKEffector*> ``.

Флаги — Final, Native, Public.

`` /Script/IKRig.IKRigFBIKSolver:GetEffectors ``

## `` IKRigLimbSolverController:GetSolverSettings ``

Получить текущие настройки вычислителя в виде структуры.
@return Структура FIKRigLimbSolverSettings с текущими настройками, используемыми вычислителем.

Результат — `` FIKRigLimbSolverSettings ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRigLimbSolverController:GetSolverSettings ``

## `` IKRigLimbSolverController:SetSolverSettings ``

Установить настройки вычислителя. Ввод — пользовательский тип структуры для этого вычислителя.
@param InSettings Структура FIKRigLimbSolverSettings, содержащая все настройки для этого вычислителя

Результат — `` void ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRigLimbSolverSettings `` | — | — |

`` /Script/IKRig.IKRigLimbSolverController:SetSolverSettings ``

## `` IKRigPoleSolverController:GetSolverSettings ``

Получить текущие настройки вычислителя в виде структуры.
@return Структура FIKRigPoleSolverSettings с текущими настройками, используемыми вычислителем.

Результат — `` FIKRigPoleSolverSettings ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRigPoleSolverController:GetSolverSettings ``

## `` IKRigPoleSolverController:SetSolverSettings ``

Установить настройки вычислителя. Ввод — пользовательский тип структуры для этого вычислителя.
@param InSettings Структура FIKRigPoleSolverSettings, содержащая все настройки для этого вычислителя

Результат — `` void ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRigPoleSolverSettings `` | — | — |

`` /Script/IKRig.IKRigPoleSolverController:SetSolverSettings ``

## `` IKRigSetTransformController:GetSolverSettings ``

Получить текущие настройки вычислителя в виде структуры.
@return Структура FIKRigSetTransformSettingsс текущими настройками, используемыми вычислителем.

Результат — `` FIKRigSetTransformSettings ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRigSetTransformController:GetSolverSettings ``

## `` IKRigSetTransformController:SetSolverSettings ``

Установить настройки вычислителя. Ввод — пользовательский тип структуры для этого вычислителя.
@param InSettings Структура FIKRigSetTransformSettings, содержащая все настройки для этого вычислителя

Результат — `` void ``.

Категория — IKRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FIKRigSetTransformSettings `` | — | — |

`` /Script/IKRig.IKRigSetTransformController:SetSolverSettings ``

## `` IKRigSolverControllerBase:GetEnabled ``

Получить информацию о том, включён ли вычислитель в стеке вычислителя ИК каркаса.
@param bIsEnabled Возвращает true, если вычислитель включён, в противном случае — false.

Результат — `` bool ``.

Категория — IKRig.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/IKRig.IKRigSolverControllerBase:GetEnabled ``

## `` IKRigSolverControllerBase:SetEnabled ``

Включение/выключение вычислителя в стеке вычислителя ИК каркаса.
@param bIsEnabled Если true, вычислитель будет работать, в противном случае false.

Результат — `` void ``.

Категория — IKRig.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsEnabled `` | `` bool `` | — | — |

`` /Script/IKRig.IKRigSolverControllerBase:SetEnabled ``

## `` RetargetProfileLibrary:CopyRetargetProfileFromRetargetAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRetargetProfile ``.

Категория — Retarget Profile.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRetargetAsset `` | `` UIKRetargeter* `` | const | — |

`` /Script/IKRig.RetargetProfileLibrary:CopyRetargetProfileFromRetargetAsset ``

## `` RetargetProfileLibrary:GetOpControllerFromRetargetProfile ``

В метаданных движка назначение этой функции не описано.

Результат — `` UIKRetargetOpControllerBase* ``.

Категория — Retarget Profile.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRetargetProfile `` | `` FRetargetProfile `` | out, reference | — |
| `` InRetargetOpName `` | `` FName `` | const | — |

`` /Script/IKRig.RetargetProfileLibrary:GetOpControllerFromRetargetProfile ``

