# MotionWarping

[Все модули](README.md)

## `` AnimNotifyState_MotionWarping:AddRootMotionModifier ``

Создаёт модификатор корневого движения из класса конфигурации, определённого в уведомлении

`` /Script/MotionWarping.AnimNotifyState_MotionWarping:AddRootMotionModifier ``

## `` MotionWarpingComponent:AddOrUpdateWarpTarget ``

Добавляет или обновляет цель корректировки движения

`` /Script/MotionWarping.MotionWarpingComponent:AddOrUpdateWarpTarget ``

## `` MotionWarpingComponent:AddOrUpdateWarpTargetFromComponent ``

Создать, добавить или обновить целевой объект, связанный с указанным названием
@param WarpTargetName Идентификатор целевого объекта корректировки
@param Component Компонент сцены, используемый для получения преобразования целевого объекта
@param BoneName Необязательная кость или держатель в компоненте, используемом для получения преобразования целевого объекта.
@param bFollowComponent Должно ли преобразование цели обновляться, пока корректировка активна. Подходит для отслеживания движущихся целей.
               Обратите внимание, что это будет на один кадр позже, если владелец задаст частоту тактов до целевого актора. Чтобы избежать этого, добавьте предварительные условия для такта.
@param LocationOffsetDirection Направление LocationOffset
@param LocationOffset Необязательное смещение переноса для применения к преобразованию, полученному из компонента
@param RotationOffset Необязательное смещение вращения для применения к преобразованию, полученному из компонента

`` /Script/MotionWarping.MotionWarpingComponent:AddOrUpdateWarpTargetFromComponent ``

## `` MotionWarpingComponent:AddOrUpdateWarpTargetFromLocation ``

Создать, добавить или обновить цель, связанную с указанным названием
@param WarpTargetName Идентификатор цели коррекции
@param TargetLocation Местоположение цели коррекции

`` /Script/MotionWarping.MotionWarpingComponent:AddOrUpdateWarpTargetFromLocation ``

## `` MotionWarpingComponent:AddOrUpdateWarpTargetFromLocationAndRotation ``

Создать, добавить или обновить цель, связанную с указанным названием
@param WarpTargetName Идентификатор цели коррекции
@param TargetLocation Местоположение цели коррекции

`` /Script/MotionWarping.MotionWarpingComponent:AddOrUpdateWarpTargetFromLocationAndRotation ``

## `` MotionWarpingComponent:AddOrUpdateWarpTargetFromTransform ``

Создать, добавить или обновить цель, связанную с указанным названием
@param WarpTargetName Идентификатор цели коррекции
@param TargetTransform Преобразование, используемое для установки местоположения и вращения цели коррекции

`` /Script/MotionWarping.MotionWarpingComponent:AddOrUpdateWarpTargetFromTransform ``

## `` MotionWarpingComponent:DisableAllRootMotionModifiers ``

Пометить все модификаторы как отключённые

`` /Script/MotionWarping.MotionWarpingComponent:DisableAllRootMotionModifiers ``

## `` MotionWarpingComponent:RemoveAllWarpTargets ``

Удаляет все цели искажения

`` /Script/MotionWarping.MotionWarpingComponent:RemoveAllWarpTargets ``

## `` MotionWarpingComponent:RemoveWarpTarget ``

Удаляет цель искажения, связанную с указанным опорным кадром

`` /Script/MotionWarping.MotionWarpingComponent:RemoveWarpTarget ``

## `` MotionWarpingComponent:RemoveWarpTargets ``

Удаляет несколько деформирующих накладок

`` /Script/MotionWarping.MotionWarpingComponent:RemoveWarpTargets ``

## `` MotionWarpingSwitchOffAngleToTargetCondition:CreateSwitchOffAngleToTargetCondition ``

Создаёт угол отключения относительно состояния цели, контролирующего угол между актором-владельцем и местоположением цели.
Если для параметра "Использовать расположение целевого объекта корректировки" установлено значение true, целевое расположение соответствует расположению целевого объекта корректировки.
Если для параметра "Использовать расположение целевого объекта корректировки" установлено значение false, целевым расположением является расположение параметра целевого актора.
@param InOwnerActor Актор, которому принадлежит компонент корректировки движения, к которому добавляется это условие выключения.
@param InEffect Что должно произойти, если для условия выключения установлено значение true
@param InOperator Оператор сравнения углов
@param InAngle Угол, с которым производится сравнение
@param bInIgnoreZAxis Должен игнорировать ось Z при сравнении углов
@param bInUseWarpTargetAsTargetLocation Должен использовать соответствующий целевой объект корректировки в качестве контекста для этого условия выключения.
Если false, будет использовать параметр TargetActor
@param InTargetActor Актор цели, используемый в качестве контекста для этого условия выключения, если для параметра "Использовать целевой объект корректировки как расположение" установлено значение false.
@return Возвращает созданное условие выключения. Это условие выключения может быть добавлено к компоненту корректировки движения с узлом добавления условия выключения.

`` /Script/MotionWarping.MotionWarpingSwitchOffAngleToTargetCondition:CreateSwitchOffAngleToTargetCondition ``

## `` MotionWarpingSwitchOffBlueprintableCondition:CreateSwitchOffBlueprintableCondition ``

Создаёт условие выключения с возможностью создания схемы из подкласса WarpingSwitchOffBlueprintableCondition.
@param InOwnerActor Актор, которому принадлежит компонент корректировки движения, к которому добавляется это условие выключения.
@param InEffect Что должно произойти, если для условия выключения установлено значение true
@param InBlueprintableCondition Подкласс WarpingSwitchOffBlueprintableCondition
@param bInUseWarpTargetAsTargetLocation Должен использовать соответствующий целевой объект корректировки в качестве контекста для этого условия выключения.
Если false, будет использовать параметр TargetActor
@param InTargetActor Актор цели, используемый в качестве контекста для этого условия выключения, если для параметра "Использовать целевой объект корректировки как расположение" установлено значение false.
@return Возвращает созданное условие выключения. Это условие выключения может быть добавлено к компоненту корректировки движения с узлом добавления условия выключения.

`` /Script/MotionWarping.MotionWarpingSwitchOffBlueprintableCondition:CreateSwitchOffBlueprintableCondition ``

## `` MotionWarpingSwitchOffCompositeCondition:CreateSwitchOffCompositeCondition ``

Создаёт комбинированное условие выключения, позволяющее комбинировать различные условия выключения с логическими операторами И/ИЛИ.
@param InOwnerActor Актор, которому принадлежит компонент корректировки движения, к которому добавляется это условие выключения.
@param InEffect Что должно произойти, если для условия выключения установлено значение true
@param InSwitchOffConditionA Первое комбинируемое условие выключения
param InLogicOperator Логические оператор, используемый для комбинации условий выключения
@param InSwitchOffConditionB Второе комбинируемое условие выключения
@param bInUseWarpTargetAsTargetLocation Должен использовать соответствующий целевой объект корректировки в качестве контекста для этого условия выключения.
Если false, будет использовать параметр TargetActor
@param InTargetActor Актор цели, используемый в качестве контекста для этого условия выключения, если для параметра "Использовать целевой объект корректировки как расположение" установлено значение false.
@return Возвращает созданное условие выключения. Это условие выключения может быть добавлено к компоненту корректировки движения с узлом добавления условия выключения.

`` /Script/MotionWarping.MotionWarpingSwitchOffCompositeCondition:CreateSwitchOffCompositeCondition ``

## `` MotionWarpingSwitchOffDistanceCondition:CreateSwitchOffDistanceCondition ``

Создаёт условие выключения с учётом расстояния, контролирующее расстояние между актором-владельцем и местоположением цели.
Если для параметра "Использовать расположение целевого объекта корректировки" установлено значение true, целевое расположение соответствует расположению целевого объекта корректировки.
Если для параметра "Использовать расположение целевого объекта корректировки" установлено значение false, целевым расположением является расположение параметра целевого актора.
@param InOwnerActor Актор, которому принадлежит компонент корректировки движения, к которому добавляется это условие выключения.
@param InEffect Что должно произойти, если для условия выключения установлено значение true
@param InOperator Оператор сравнения расстояний
@param InAxesType Указатель оси, для которой должно рассчитываться расстояние
@param InDistance Сравниваемое расстояние
@param InbUseWarpTargetAsTargetLocation Должен использовать соответствующий целевой объект корректировки в качестве контекста для этого условия выключения.
Если false, будет использовать параметр TargetActor
@param InTargetActor Актор цели, используемый в качестве контекста для этого условия выключения, если для параметра "Использовать целевой объект корректировки как расположение" установлено значение false.
@return Созданное условие выключения. Это условие выключения может быть добавлено к компоненту корректировки движения с узлом добавления условия выключения.

`` /Script/MotionWarping.MotionWarpingSwitchOffDistanceCondition:CreateSwitchOffDistanceCondition ``

## `` MotionWarpingUtilities:ExtractBoneTransformFromAnimationAtTime ``

Извлечь преобразование кости из анимации с указанным временем

`` /Script/MotionWarping.MotionWarpingUtilities:ExtractBoneTransformFromAnimationAtTime ``

## `` MotionWarpingUtilities:ExtractRootMotionFromAnimation ``

Извлечь преобразование корневого движения из смежного диапазона положений

`` /Script/MotionWarping.MotionWarpingUtilities:ExtractRootMotionFromAnimation ``

## `` MotionWarpingUtilities:GetMotionWarpingWindowsForWarpTargetFromAnimation ``

@return Возвращает все окна MotionWarping в предоставленной анимации для заданной цели искажения

`` /Script/MotionWarping.MotionWarpingUtilities:GetMotionWarpingWindowsForWarpTargetFromAnimation ``

## `` MotionWarpingUtilities:GetMotionWarpingWindowsFromAnimation ``

@return Возвращает все окна MotionWarping в предоставленной анимации

`` /Script/MotionWarping.MotionWarpingUtilities:GetMotionWarpingWindowsFromAnimation ``

## `` RootMotionModifier_PrecomputedWarp:SetAlignOffset ``

Для автоматизации настройки AlignOffset в конце NotifyState

`` /Script/MotionWarping.RootMotionModifier_PrecomputedWarp:SetAlignOffset ``

