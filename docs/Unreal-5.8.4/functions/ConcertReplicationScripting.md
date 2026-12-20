# ConcertReplicationScripting

[Все модули](README.md)

## `` ConcertReplicationBlueprintFunctionLibrary:GetAllProperties ``

Получает все свойства в классе, которые подходят для копирования.
@param Class Класс для выполнения поиска
@return Все свойства в классе, которые подходят для копирования.

`` /Script/ConcertReplicationScripting.ConcertReplicationBlueprintFunctionLibrary:GetAllProperties ``

## `` ConcertReplicationBlueprintFunctionLibrary:GetChildProperties ``

Возвращает все дочерние свойства родительского элемента, которые допустимы для копирования.
@param Parent Свойство, для которого нужно найти дочерние свойства
@param Class Класс, в котором следует искать
@param bOnlyDirect Нужны или нет только прямые дочерние элементы родительского элемента
@return Все дочерние свойства родительского элемента, которые допустимы для копирования.

`` /Script/ConcertReplicationScripting.ConcertReplicationBlueprintFunctionLibrary:GetChildProperties ``

## `` ConcertReplicationBlueprintFunctionLibrary:GetPropertiesIn ``

Строит массив путей к свойствам, проходящих заданный фильтр.

@param Class Класс, в котором нужно искать свойства
@param Filter Фильтр, определяющий, нужно или нет включать путь к свойству

@return Массив всех путей к свойствам в заданном классе, прошедших фильтр

`` /Script/ConcertReplicationScripting.ConcertReplicationBlueprintFunctionLibrary:GetPropertiesIn ``

## `` ConcertReplicationBlueprintFunctionLibrary:GetPropertyFromLeaf ``

Получает свойство по индексу, начиная с конечного свойства.
Пример: конечный индекс 0 для ["RelativeLocation", "X"] вернёт "X".

@param Path Путь к свойству, из которого нужно получить подсвойство.
@param Index Индекс в пути, считая справа, конечное свойство.

@return Название свойства по индексу или None, если индекс недопустим.

`` /Script/ConcertReplicationScripting.ConcertReplicationBlueprintFunctionLibrary:GetPropertyFromLeaf ``

## `` ConcertReplicationBlueprintFunctionLibrary:GetPropertyFromRoot ``

Получает свойство по индексу, начиная с корневого свойства.
Пример: корневой индекс 0 для ["RelativeLocation", "X"] вернёт "RelativeLocation".

@param Path Путь к свойству, из которого нужно получить подсвойство.
@param Index Индекс в пути, считая слева, корневое свойство.

@return Название свойства по индексу или None, если индекс недопустим.

`` /Script/ConcertReplicationScripting.ConcertReplicationBlueprintFunctionLibrary:GetPropertyFromRoot ``

## `` ConcertReplicationBlueprintFunctionLibrary:GetPropertyStringPath ``

Получает путь в виде массива строк.
Пример: ["RelativeLocation", "X"]

@param Path Путь к свойству для извлечения

@return Путь в виде массива строк

`` /Script/ConcertReplicationScripting.ConcertReplicationBlueprintFunctionLibrary:GetPropertyStringPath ``

## `` ConcertReplicationBlueprintFunctionLibrary:IsChildOf ``

Проверяет, является или нет ToTest дочерним свойством родителя.

@param ToTest Свойство — нужно проверить, является оно или нет дочерним свойством
@param Parent Свойство, которое предполагается родительским для ToTest

@return Является или нет ToTest дочерним свойством родительского элемента

`` /Script/ConcertReplicationScripting.ConcertReplicationBlueprintFunctionLibrary:IsChildOf ``

## `` ConcertReplicationBlueprintFunctionLibrary:IsDirectChildOf ``

Проверяет, является ToTest или нет прямым дочерним свойством родителя.

@param ToTest Свойство — нужно проверить, является оно или нет дочерним свойством
@param Parent Свойство, которое предполагается родительским для ToTest

@return Является ToTest или нет прямым дочерним свойством родительского элемента

`` /Script/ConcertReplicationScripting.ConcertReplicationBlueprintFunctionLibrary:IsDirectChildOf ``

## `` ConcertReplicationBlueprintFunctionLibrary:MakePropertyChainByLiteralPath ``

Пытается создать цепочку свойств Concert, указав путь вручную.

@param Class Класс, в котором нужно искать путь к свойству
@param PathToProperty Путь к свойству
@param Result Конечный путь

@return Действителен результат или нет.

`` /Script/ConcertReplicationScripting.ConcertReplicationBlueprintFunctionLibrary:MakePropertyChainByLiteralPath ``

## `` ConcertReplicationBlueprintFunctionLibrary:ToString ``

Преобразует свойство в строку

`` /Script/ConcertReplicationScripting.ConcertReplicationBlueprintFunctionLibrary:ToString ``

