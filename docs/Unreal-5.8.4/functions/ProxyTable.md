# ProxyTable

[Все модули](README.md)

## `` ProxyTableFunctionLibrary:EvaluateProxyAsset ``

Разрешает ресурс прокси и возвращает выбранный объект UObject или null

@param ContextObject                  (вх.) Объект, из которого считываются таблица прокси и параметры всех вложенных таблиц выбора, которые необходимо рассчитать
@param ProxyAsset                             (вх.) Ресурс ProxyAsset
@param ObjectClass                    (вх.) Ожидаемый тип итоговых объектов

`` /Script/ProxyTable.ProxyTableFunctionLibrary:EvaluateProxyAsset ``

## `` ProxyTableFunctionLibrary:EvaluateProxyTable ``

Временная функция обратной совместимости!  Переходите на EvaluateProxyAsset

@param ContextObject                  (вх.) Объект, из которого считываются параметры таблицы выбора
@param ProxyTable                             (вх.) Ресурс ProxyTable
@param Key                                    (вх.) Ключ из ресурса ProxyTable

`` /Script/ProxyTable.ProxyTableFunctionLibrary:EvaluateProxyTable ``

## `` ProxyTableFunctionLibrary:GetProxyTableEntries ``

Получить все записи в ProxyTable в виде отображения ProxyAsset на соответствующее значение UObject.
Только для редактора: использует API только для редактора (GetReferencedObject), недоступные в конвертированных сборках.

@param ProxyTable (вх.) Ресурс ProxyTable, из которого считываются записи
@return Отображение ProxyAsset на соответствующее значение UObject

`` /Script/ProxyTable.ProxyTableFunctionLibrary:GetProxyTableEntries ``

## `` ProxyTableFunctionLibrary:MakeLookupProxy ``

Создать структуру LookupProxy

@param Chooser                                (вх.) Ресурс ChooserTable для расчёта

`` /Script/ProxyTable.ProxyTableFunctionLibrary:MakeLookupProxy ``

