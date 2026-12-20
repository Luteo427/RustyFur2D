# HttpBlueprint

[Все модули](README.md)

## `` HttpBlueprintFunctionLibrary:AddHeader ``

Добавляет новый заголовок

@Param HeaderObject: Структура, содержащая все заголовки
@Param NewHeader: Название заголовка
@Param NewHeaderValue: Значение нового заголовка

`` /Script/HttpBlueprint.HttpBlueprintFunctionLibrary:AddHeader ``

## `` HttpBlueprintFunctionLibrary:GetAllHeaders ``

Возвращает все заголовки и их значения по значению

`` /Script/HttpBlueprint.HttpBlueprintFunctionLibrary:GetAllHeaders ``

## `` HttpBlueprintFunctionLibrary:GetAllHeaders_Map ``

Возвращает все заголовки и их значения в виде карты по значению

`` /Script/HttpBlueprint.HttpBlueprintFunctionLibrary:GetAllHeaders_Map ``

## `` HttpBlueprintFunctionLibrary:GetHeaderValue ``

Получить значение, связанное с названием заголовка

@Param HeaderObject: структура, содержащая все заголовки
@Param HeaderName: название заголовка
@Param OutHeaderValue: значение заголовка. Пустое, если заголовок не удалось найти
@Return Статус выполнения операции

`` /Script/HttpBlueprint.HttpBlueprintFunctionLibrary:GetHeaderValue ``

## `` HttpBlueprintFunctionLibrary:RemoveHeader ``

Удаляет заголовок из HeaderObject

@Param HeaderObject: Структура, содержащая все заголовки
@Param HeaderToRemove: Ключ удаляемого заголовка
@Return Статус выполнения операции. Значение false скорее всего означает, что ключ не существует в HeaderObject

`` /Script/HttpBlueprint.HttpBlueprintFunctionLibrary:RemoveHeader ``

