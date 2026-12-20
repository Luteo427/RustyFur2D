# MaterialValidation

[Все модули](README.md)

## `` MaterialValidationGroup:GetMaterialPaths ``

Получить ресурсы UMaterial, преобразованные в FSoftObjectPaths.

`` /Script/MaterialValidation.MaterialValidationGroup:GetMaterialPaths ``

## `` MaterialValidationGroup:UpdateMaterials ``

Добавить все ресурсы материала, найденные по путям поиска материала.
У новых ресурсов материала списки перестановок будут пустыми.

`` /Script/MaterialValidation.MaterialValidationGroup:UpdateMaterials ``

## `` MaterialValidationGroup:UpdatePermutations ``

Обновить текущее состояние всех материалов.
Для каждого материала так будет перенесена иерархия материалов и будут добавлены все существующие перестановки в список перестановок.

`` /Script/MaterialValidation.MaterialValidationGroup:UpdatePermutations ``

## `` MaterialValidationLibrary:AddMissingMaterialsToGroup ``

Добавить все материалы UMaterials в группу проверки материалов, находящуюся в каталоге поиска материалов.
При этом будут только добавлены материалы, а существующие материалы удалены не будут.
Перестановки материалов не обновляются, и поэтому у новых материалов не будет одобренных перестановок.

@param InGroup                               Группа для добавления материалов.

`` /Script/MaterialValidation.MaterialValidationLibrary:AddMissingMaterialsToGroup ``

## `` MaterialValidationLibrary:GetAllGroups ``

Получить все настроенные группы проверки материала.

@param OutGroups             Возвращаемый массив групп.
@param bInSyncLoad   Загружать групповые ресурсы синхронно. Если false, выгруженные объекты группы не возвращаются, но для них активируется трииггер асинхронной загрузки.

`` /Script/MaterialValidation.MaterialValidationLibrary:GetAllGroups ``

## `` MaterialValidationLibrary:GetMaterialHierarchyInfo ``

Получить все данные экземпляра материала для одиночной иерархии материалов.

@param       InGroup                         Используемая группа.
@param       InBaseMaterialPath      Путь рассчитываемого базового материала.
@param       OutInfo                         Возвращает объект, содержащий все данные экземпляра материала.

`` /Script/MaterialValidation.MaterialValidationLibrary:GetMaterialHierarchyInfo ``

## `` MaterialValidationLibrary:GetMaterialProperties ``

Получить все свойства материала для иерархии материалов.

@param       InInfo                  Полная информация об иерархии. Обычно это преобразуется предварительным вызовом функции GetMaterialHierarchyInfo().
@param       OutProperties   Возвращает массив описаний свойств.

`` /Script/MaterialValidation.MaterialValidationLibrary:GetMaterialProperties ``

## `` MaterialValidationLibrary:GetMaterialPropertyValues ``

Получить все значения свойства материала для экземпляра материала в иерархии материалов.

@param       InInfo                  Полная информация об иерархии. Обычно это преобразуется предварительным вызовом функции GetMaterialHierarchyInfo().
@param       InMaterialIndex Индекс экземпляра материала в иерархии. Экземпляры расположены в порядке, заданном с помощью FMaterialDatabaseAssetHierarchyInfo::MaterialPaths.
@param       OutValues               Возвращает массив значений свойств, по одному для каждого из свойств материала, возвращаемого функцией GetProperties().

`` /Script/MaterialValidation.MaterialValidationLibrary:GetMaterialPropertyValues ``

## `` MaterialValidationLibrary:GetMaterialValidationDescDiff ``

Получить разницу между двумя версиями группы проверки UMaterial для одиночного базового материала.
Сравнивает необработанные сохраняющиеся данные. Зависимость от реестра ресурсов отсутствует, применяется для удалённых экземпляров.
Первая запись в OutDiffs всегда содержит запись о базовом материале, если она изменена.

@param       InGroupOld                              Предыдущая версия группы для сравнения.
@param       InGroupOld                              Более новая версия группы для сравнения.
@param       InBaseMaterialPath              Путь базового материала, который следует найти в группа, и сравнение.
@param       bAllowAssetLoad                 Если true, базовый UMaterial загружается для преобразования названий статичных параметров. Если false, статичным параметрам присваивается типовое название.
@param       OutDiffs                                Возвращает по одной записи на каждый изменённый экземпляр материала. Пусто, если различия не найдены.

`` /Script/MaterialValidation.MaterialValidationLibrary:GetMaterialValidationDescDiff ``

## `` MaterialValidationLibrary:GetModifiedShaderCount ``

Получить количество шейдеров, используемых всеми перестановками базового материала, принимая во внимание локальные изменения в материалах.

@param       InGroup                         Используемая группа.
@param       InMaterial                      Рассчитываемый базовый материал.
@param       InModifiedObjects               Массив загруженных объектов материала, которые должны использоваться вместо соответствующих значений базы данных при расчёте перестановок.
@param       InReplacementObjects    Массив загруженных объектов материала, синхронизируемый с InModifiedObjects. Если соответствующий элемент массива существует и действителен, он используется для замены
                                                                     объекта в InModifiedObjects при расчёте перестановок. Это можно использовать для расчёта влияния использования другого объекта.
@param       bForceLoadObjects               Если true, любой ресурс иерархии, которого пока нет в памяти, синхронно загружается с диска.

@returns     Общее количество шейдеров. Это значение является примерным и рассчитывается без активации загрузки ресурсов, если bForceLoad=false.

`` /Script/MaterialValidation.MaterialValidationLibrary:GetModifiedShaderCount ``

## `` MaterialValidationLibrary:GetShaderCount ``

Получить количество шейдеров, используемых всеми вариациями базового материала, используя только информацию, хранящуюся в группе.

@param       InGroup                         Используемая группа.
@param       InMaterial                      Рассчитываемый базовый материал.

@returns     Возвращает общее количество шейдеров, рассчитанное на момент последнего обновления группы.

`` /Script/MaterialValidation.MaterialValidationLibrary:GetShaderCount ``

## `` MaterialValidationLibrary:IsMaterialInGroup ``

Узнать, принадлежит ли материал группе.

@param       InGroup                         Используемая группа.
@param       InMaterial                      Проверяемый материал.
@param       bOutIsInGroupPath       Возвращает true, если материал находится на пути поиска группы проверки.
@param       bOutIsInGroup           Возвращает true, если материал находится в списке материалов группы проверки.

`` /Script/MaterialValidation.MaterialValidationLibrary:IsMaterialInGroup ``

## `` MaterialValidationLibrary:IsMaterialInstanceInGroup ``

Узнать, относится ли экземпляр материала к этой группе и есть ли у него известная перестановка.

@param       InGroup                                                 Используемая группа.
@param       InMaterialInstance                              Проверяемый экземпляр материала.
@param       bOutMaterialInGroup                             Возвращает true, если базовый материал находится в списке материалов группы проверки.
@param       bOutMaterialPermutationInGroup  Возвращает true, если перестановка экземпляра материала находится в списке перестановок.

`` /Script/MaterialValidation.MaterialValidationLibrary:IsMaterialInstanceInGroup ``

## `` MaterialValidationLibrary:RemoveInvalidMaterialsFromGroup ``

Убрать из группы проверки материалов все материалы UMaterials, которые больше не существуют на диске.

@param InGroup       Обновляемая группа.

`` /Script/MaterialValidation.MaterialValidationLibrary:RemoveInvalidMaterialsFromGroup ``

## `` MaterialValidationLibrary:ResetGroup ``

Удалить все материалы UMaterial из группы проверки материалов.

@param InGroup       Сбрасываемая группа.

`` /Script/MaterialValidation.MaterialValidationLibrary:ResetGroup ``

## `` MaterialValidationLibrary:UpdateMaterialPermutationsInGroup ``

Пересчитать и повторно зарегистрировать все имеющиеся перестановки для всех существующих материалов в группе проверки материалов (загрузка и анализ дерева экземпляров материалов может занимать много времени).

@param InGroup       Обновляемая группа.

`` /Script/MaterialValidation.MaterialValidationLibrary:UpdateMaterialPermutationsInGroup ``

