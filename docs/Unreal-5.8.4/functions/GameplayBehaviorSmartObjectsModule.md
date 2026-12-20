# GameplayBehaviorSmartObjectsModule

[Все модули](README.md)

## `` AITask_UseGameplayBehaviorSmartObject:MoveToAndUseSmartObjectWithGameplayBehavior ``

Вспомогательная функция для создания AITask, которая взаимодействует с ячейкой SmartObject в соответствии с определением GameplayBehavior.
@param Controller Контроллер, который переместится к местоположению ячейки и для которого прикреплённая пешка будет участвовать в GameplayBehavior.
@param ClaimHandle Дескриптор уже занятой ячейки.
@param bLockAILogic Указывает, добавляет ли задача UAIResource_Logic в набор запрошенных ресурсов
@return AITask, осуществляющая перемещение к местоположению ячейки и последующее выполнение GameplayBehavior.

`` /Script/GameplayBehaviorSmartObjectsModule.AITask_UseGameplayBehaviorSmartObject:MoveToAndUseSmartObjectWithGameplayBehavior ``

## `` AITask_UseGameplayBehaviorSmartObject:UseSmartObjectWithGameplayBehavior ``

Вспомогательная функция для создания AITask, которая взаимодействует с ячейкой SmartObject в соответствии с определением GameplayBehavior
В этой версии взаимодействие начинается на месте, поэтому актор должен находиться в нужном положении.
@param Controller Контроллер, для которого прикреплённая пешка будет участвовать в GameplayBehavior.
@param ClaimHandle Дескриптор уже занятой ячейки.
@param bLockAILogic Указывает, добавляет ли задача UAIResource_Logic в набор запрошенных ресурсов
@return AITask, выполняющая GameplayBehavior.

`` /Script/GameplayBehaviorSmartObjectsModule.AITask_UseGameplayBehaviorSmartObject:UseSmartObjectWithGameplayBehavior ``

