# DataRegistryToolset

[Все модули](README.md)

## `` DataRegistryTools:GetItems ``

Возвращает кэшированные данные элемента.
Элементы должны быть загружены в кэш реестра, чтобы быть возвращёнными.
@param RegistryName Название реестра.
@param ItemNames Названия получаемых элементов.
@return Возвращает словарь, сопоставляющий имя элемента с данными его структуры. Названия, не найденные в кэше,
  просто опускаются в результате.

`` /Script/DataRegistryToolset.DataRegistryTools:GetItems ``

## `` DataRegistryTools:GetRegistryInfo ``

Возвращает подробную информацию об определённом реестре.
@param RegistryName Название реестра.
@return Возвращает подробную информацию, включая описание и формат идентификатора.

`` /Script/DataRegistryToolset.DataRegistryTools:GetRegistryInfo ``

## `` DataRegistryTools:GetSchema ``

Возвращает схему структуры элемента в формате JSON.
@param RegistryName Название реестра.
@return Возвращает строку JSON, описывающую поля и типы структуры.

`` /Script/DataRegistryToolset.DataRegistryTools:GetSchema ``

## `` DataRegistryTools:ListDataSources ``

Возвращает источники, определённые редактором и настроенные в реестре данных.
Это источники в том виде, в котором они заданы в ресурсе реестра, до любого раскрытия
мета-источников
 в среде выполнения.@param RegistryName Название реестра.
@return Возвращает список сводок источников в порядке определения.

`` /Script/DataRegistryToolset.DataRegistryTools:ListDataSources ``

## `` DataRegistryTools:ListItems ``

Возвращает все названия элементов в реестре данных.
@param RegistryName Название реестра.
@return Все названия элементов, определённые в реестре, в порядке реестра.

`` /Script/DataRegistryToolset.DataRegistryTools:ListItems ``

## `` DataRegistryTools:ListRegistries ``

Возвращает названия всех зарегистрированных реестров данных.
@param StructFilter Если не пустой, возвращаются только те реестры, чья структура элемента
  наследуется от этой структуры.
@return Список названий реестров.

`` /Script/DataRegistryToolset.DataRegistryTools:ListRegistries ``

## `` DataRegistryTools:ListRuntimeSources ``

Возвращает источники среды выполнения для реестра данных.
Это расширенный список, включающий переходные дочерние источники, созданные из метаисточников.
Будет совпадать с ListDataSources, если в реестре нет мета-источников.
@param RegistryName Название реестра.
@return Возвращает список сводок источников в порядке среды выполнения.

`` /Script/DataRegistryToolset.DataRegistryTools:ListRuntimeSources ``

