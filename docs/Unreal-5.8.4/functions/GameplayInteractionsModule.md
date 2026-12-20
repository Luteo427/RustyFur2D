# GameplayInteractionsModule

[Все модули](README.md)

## `` AITask_UseGameplayInteraction:MoveToAndUseSmartObjectWithGameplayInteraction ``

Вспомогательная функция для создания AITask, которая взаимодействует с ячейкой SmartObject через определение GameplayInteraction
@param Controller Контроллер, который переместится в местоположение ячейки и который (или прикреплённая к нему пешка, если таковая имеется) будет участвовать во взаимодействии.
@param ClaimHandle Дескриптор уже занятой ячейки.
@param bLockAILogic Указывает, добавляет ли задача UAIResource_Logic в набор запрошенных ресурсов
@return Возвращает AITask, выполняющую перемещение и взаимодействие.

`` /Script/GameplayInteractionsModule.AITask_UseGameplayInteraction:MoveToAndUseSmartObjectWithGameplayInteraction ``

## `` AITask_UseGameplayInteraction:UseSmartObjectWithGameplayInteraction ``

Вспомогательная функция для создания AITask, которая взаимодействует с ячейкой SmartObject через определение GameplayInteraction.
В этой версии взаимодействие начинается на месте, поэтому актор должен находиться в нужном положении.
@param Controller Контроллер (или прикреплённая к нему пешка, если таковая имеется), который будет участвовать взаимодействии.
@param ClaimHandle Дескриптор уже занятой ячейки.
@param bLockAILogic Указывает, добавляет ли задача UAIResource_Logic в набор запрошенных ресурсов
@return Возвращает AITask, выполняющую GameplayInteraction.

`` /Script/GameplayInteractionsModule.AITask_UseGameplayInteraction:UseSmartObjectWithGameplayInteraction ``

