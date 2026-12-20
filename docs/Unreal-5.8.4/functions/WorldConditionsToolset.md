# WorldConditionsToolset

[Все модули](README.md)

## `` WorldConditionTools:GetConditionDescription ``

Возвращает удобочитаемое описание одного условия мира.
Условие должно быть передано как FInstancedStruct, содержащая структуру, производную от FWorldConditionBase.
@param Condition Экземпляр структуры, содержащий условие мира.
@return Текстовое описание условия или пустая строка, если условие недопустимо.

`` /Script/WorldConditionsToolset.WorldConditionTools:GetConditionDescription ``

## `` WorldConditionTools:GetQueryDescription ``

Возвращает удобочитаемое описание запроса условия мира.
@param QueryDefinition Определение запроса для описания.
@return Текстовое описание всех условий в запросе.

`` /Script/WorldConditionsToolset.WorldConditionTools:GetQueryDescription ``

